use std::env;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use abantofs_v24::afs::database::{DbRecord, ModelRecordKind, PersistentDatabase};
use abantofs_v24::afs::format::mount_and_heal_mirrors;
use abantofs_v24::afs::query::QueryProcessor;
use abantofs_v24::afs::vfs::{CowVfs, InodeKind};
use abantofs_v24::drivers::{BlockDevice, BlockError};
use abantofs_v24::{AFS_V24_DATA_START_LBA, AFS_V24_DB_START_LBA};

/// Host std File-backed BlockDevice operating directly on abantofs.img or raw block files.
pub struct FileBlockDevice {
    file: File,
    sectors: u64,
}

impl FileBlockDevice {
    pub fn open(path: &Path) -> std::io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        let len = file.metadata()?.len();
        Ok(Self {
            file,
            sectors: len / 512,
        })
    }

    fn ensure_capacity(&mut self, lba: u64) -> Result<(), BlockError> {
        if lba >= self.sectors {
            let new_sectors = lba + 64;
            self.file
                .set_len(new_sectors * 512)
                .map_err(|_| BlockError::IoFailure)?;
            self.sectors = new_sectors;
        }
        Ok(())
    }
}

impl BlockDevice for FileBlockDevice {
    fn total_sectors(&self) -> u64 {
        self.sectors
    }

    fn read_sector(&self, lba: u64, out: &mut [u8; 512]) -> Result<(), BlockError> {
        if lba >= self.sectors {
            *out = [0u8; 512];
            return Ok(());
        }
        let mut f = &self.file;
        f.seek(SeekFrom::Start(lba * 512))
            .map_err(|_| BlockError::IoFailure)?;
        f.read_exact(out).map_err(|_| BlockError::IoFailure)?;
        Ok(())
    }

    fn write_sector(&mut self, lba: u64, data: &[u8; 512]) -> Result<(), BlockError> {
        self.ensure_capacity(lba)?;
        self.file
            .seek(SeekFrom::Start(lba * 512))
            .map_err(|_| BlockError::IoFailure)?;
        self.file.write_all(data).map_err(|_| BlockError::IoFailure)?;
        Ok(())
    }

    fn flush_epoch(&mut self) -> Result<(), BlockError> {
        self.file.sync_all().map_err(|_| BlockError::IoFailure)
    }
}

/// Keeps CowVfs and PersistentDatabase CoW page allocations strictly collision-free
/// above `AFS_V24_DATA_START_LBA + 2` (32,770..total_sectors), away from mirrors at 32000..32767.
fn shared_alloc_floor(dev: &FileBlockDevice) -> u64 {
    let mut floor = AFS_V24_DATA_START_LBA + 2;
    if let Ok(vfs) = CowVfs::mount(dev, AFS_V24_DATA_START_LBA) {
        floor = floor.max(vfs.next_free_lba());
    }
    if let Ok(db) = PersistentDatabase::mount(dev, AFS_V24_DB_START_LBA) {
        floor = floor.max(db.next_free_lba());
    }
    floor
}

fn open_or_init_vfs(dev: &mut FileBlockDevice) -> Result<CowVfs, BlockError> {
    let floor = shared_alloc_floor(dev);
    let mut vfs = match CowVfs::mount(dev, AFS_V24_DATA_START_LBA) {
        Ok(v) => v,
        Err(_) => CowVfs::format_at(dev, AFS_V24_DATA_START_LBA, floor)?,
    };
    vfs.ensure_alloc_floor(floor);
    Ok(vfs)
}

fn open_or_init_db(dev: &mut FileBlockDevice) -> Result<PersistentDatabase, BlockError> {
    let floor = shared_alloc_floor(dev);
    let mut db = match PersistentDatabase::mount(dev, AFS_V24_DB_START_LBA) {
        Ok(d) => d,
        Err(BlockError::NoValidEpoch) => {
            PersistentDatabase::format_at(dev, AFS_V24_DB_START_LBA, floor)?
        }
        Err(e) => return Err(e),
    };
    db.ensure_alloc_floor(floor);
    Ok(db)
}

fn parse_vec4(s: &str) -> [i32; 4] {
    let parts: Vec<i32> = s
        .split(',')
        .map(|p| p.trim().parse::<i32>().expect("invalid vector integer"))
        .collect();
    assert_eq!(parts.len(), 4, "vector must have exactly 4 comma-separated i32 values (e.g. 10,20,30,40)");
    [parts[0], parts[1], parts[2], parts[3]]
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!(
            "AbantoFS v24 CLI — Usage: afs-cli <info|scrub|ls|mkdir|write|cat|snapshot|rollback|db-put|db-get|db-del|db-ls|db-query|db-vec> <image.img> [args...]"
        );
        std::process::exit(1);
    }

    let cmd = args[1].as_str();
    let img_path = Path::new(&args[2]);
    let mut dev = FileBlockDevice::open(img_path).expect("failed to open volume image");
    let (sb, desc, healed) = mount_and_heal_mirrors(&mut dev).expect("invalid AFS v24 mirrors");

    match cmd {
        "info" => {
            let label = String::from_utf8_lossy(sb.label_str_bytes());
            println!(
                "AFS v24 Volume: {} | Horizon: {} CE | Parity: RS({}, {}) | Engines: {} | Mirrors Healed: {}",
                label, desc.eternity_horizon_year, desc.parity_n, desc.parity_k, desc.active_engines, healed
            );
        }
        "scrub" => {
            println!("Scrub complete. Corrupted mirrors self-healed: {}", healed);
        }
        "mkdir" => {
            let path = args.get(3).expect("missing dir path");
            let mut vfs = open_or_init_vfs(&mut dev).unwrap();
            vfs.create_dir(&mut dev, path.as_bytes()).unwrap();
            println!("Created CoW directory {} (epoch {})", path, vfs.epoch());
        }
        "write" => {
            let path = args.get(3).expect("missing file path");
            let data = args.get(4).expect("missing file content");
            let mut vfs = open_or_init_vfs(&mut dev).unwrap();
            let ep = vfs.write_file(&mut dev, path.as_bytes(), data.as_bytes()).unwrap();
            println!("Committed CoW file {} ({} bytes) at epoch {}", path, data.len(), ep);
        }
        "cat" => {
            let path = args.get(3).expect("missing file path");
            let vfs = open_or_init_vfs(&mut dev).unwrap();
            let mut buf = vec![0u8; 65536];
            let sz = vfs.read_file(&dev, path.as_bytes(), &mut buf).expect("file not found or checksum error");
            println!("{}", String::from_utf8_lossy(&buf[..sz]));
        }
        "ls" => {
            let vfs = open_or_init_vfs(&mut dev).unwrap();
            vfs.for_each_inode(&dev, |inode| {
                let kind = if inode.kind == InodeKind::Dir { "DIR " } else { "FILE" };
                println!("{} {:>8} B  {}", kind, inode.size_bytes, String::from_utf8_lossy(inode.path_bytes()));
            })
            .unwrap();
        }
        "snapshot" => {
            let name = args.get(3).expect("missing snapshot name");
            let mut vfs = open_or_init_vfs(&mut dev).unwrap();
            let ep = vfs.take_snapshot(&mut dev, name.as_bytes()).unwrap();
            println!("Snapshot '{}' pinned at epoch {}", name, ep);
        }
        "rollback" => {
            let name = args.get(3).expect("missing snapshot name");
            let mut vfs = open_or_init_vfs(&mut dev).unwrap();
            let ep = vfs.rollback_snapshot(&mut dev, name.as_bytes()).unwrap();
            println!("Rolled back cleanly to snapshot '{}' (new epoch {})", name, ep);
        }
        "db-put" => {
            let table = args.get(3).expect("missing table name");
            let key = args.get(4).expect("missing record key");
            let value = args.get(5).expect("missing record value");
            let mut kind = ModelRecordKind::RelationalRow;
            let mut score: i64 = 0;
            let mut vec = [0i32; 4];
            let mut i = 6;
            while i < args.len() {
                match args[i].as_str() {
                    "--kind" => {
                        let kstr = args.get(i + 1).expect("missing value for --kind");
                        kind = ModelRecordKind::from_str_bytes(kstr.as_bytes())
                            .expect("kind must be row|vec|graph|log");
                        i += 2;
                    }
                    "--score" => {
                        score = args.get(i + 1).expect("missing --score value").parse().expect("invalid i64");
                        i += 2;
                    }
                    "--vec" => {
                        vec = parse_vec4(args.get(i + 1).expect("missing --vec value"));
                        if kind == ModelRecordKind::RelationalRow {
                            kind = ModelRecordKind::VectorEmbedding;
                        }
                        i += 2;
                    }
                    other => {
                        eprintln!("Unknown flag: {}", other);
                        std::process::exit(1);
                    }
                }
            }
            let mut db = open_or_init_db(&mut dev).unwrap();
            let (id, ep) = db
                .put(&mut dev, kind, table.as_bytes(), key.as_bytes(), value.as_bytes(), vec, score)
                .expect("db-put failed");
            println!(
                "Committed DB record id={} [{}::{}:{}] score={} at epoch {}",
                id,
                kind.label_str(),
                table,
                key,
                score,
                ep
            );
        }
        "db-get" => {
            let table = args.get(3).expect("missing table name");
            let key = args.get(4).expect("missing record key");
            let db = open_or_init_db(&mut dev).unwrap();
            match db.get(&dev, table.as_bytes(), key.as_bytes()).unwrap() {
                Some(rec) => println!(
                    "id={} kind={} epoch={} table={} key={} score={} vec={:?} value={}",
                    rec.id,
                    rec.kind.label_str(),
                    rec.epoch,
                    String::from_utf8_lossy(rec.table_bytes()),
                    String::from_utf8_lossy(rec.key_bytes()),
                    rec.score_or_weight,
                    rec.vector,
                    String::from_utf8_lossy(rec.value_bytes())
                ),
                None => {
                    eprintln!("Record {}:{} not found", table, key);
                    std::process::exit(1);
                }
            }
        }
        "db-del" => {
            let table = args.get(3).expect("missing table name");
            let key = args.get(4).expect("missing record key");
            let mut db = open_or_init_db(&mut dev).unwrap();
            let ep = db.delete(&mut dev, table.as_bytes(), key.as_bytes()).expect("record not found");
            println!("Deleted {}:{} (new DB epoch {})", table, key, ep);
        }
        "db-ls" => {
            let table_filter = args.get(3).map(|s| s.as_str());
            let db = open_or_init_db(&mut dev).unwrap();
            let mut matched = 0usize;
            db.for_each_record(&dev, |rec| {
                if let Some(tbl) = table_filter {
                    if rec.table_bytes() != tbl.as_bytes() {
                        return;
                    }
                }
                println!(
                    "#{:<3} [{:<5}] ep={:<3} {}.{} score={} vec={:?} | {}",
                    rec.id,
                    rec.kind.label_str(),
                    rec.epoch,
                    String::from_utf8_lossy(rec.table_bytes()),
                    String::from_utf8_lossy(rec.key_bytes()),
                    rec.score_or_weight,
                    rec.vector,
                    String::from_utf8_lossy(rec.value_bytes())
                );
                matched += 1;
            })
            .unwrap();
            println!("Total rows: {} (DB epoch {})", matched, db.epoch());
        }
        "db-query" => {
            let query_str = args.get(3).expect("missing query string (e.g. \"SELECT * FROM users WHERE score >= 50\")");
            let db = open_or_init_db(&mut dev).unwrap();
            let mut rows = Vec::new();
            let (count, order_desc) =
                QueryProcessor::for_each_sql_match(&db, &dev, query_str.as_bytes(), |rec| rows.push(*rec))
                    .expect("invalid query syntax");
            if order_desc {
                rows.sort_by(|a, b| b.score_or_weight.cmp(&a.score_or_weight));
            }
            for rec in &rows {
                println!(
                    "#{:<3} [{:<5}] ep={:<3} {}.{} score={} | {}",
                    rec.id,
                    rec.kind.label_str(),
                    rec.epoch,
                    String::from_utf8_lossy(rec.table_bytes()),
                    String::from_utf8_lossy(rec.key_bytes()),
                    rec.score_or_weight,
                    String::from_utf8_lossy(rec.value_bytes())
                );
            }
            println!("Matched {} record(s) at DB epoch {}", count, db.epoch());
        }
        "db-vec" => {
            let table = args.get(3).expect("missing table name (or *)");
            let qvec = parse_vec4(args.get(4).expect("missing vector (e.g. 10,20,30,40)"));
            let mut top_k = 5usize;
            let mut max_ep: Option<u64> = None;
            let mut i = 5;
            while i < args.len() {
                match args[i].as_str() {
                    "--top" => {
                        top_k = args.get(i + 1).expect("missing --top value").parse().expect("invalid usize");
                        i += 2;
                    }
                    "--epoch" => {
                        max_ep = Some(args.get(i + 1).expect("missing --epoch value").parse().expect("invalid u64"));
                        i += 2;
                    }
                    other => {
                        eprintln!("Unknown flag: {}", other);
                        std::process::exit(1);
                    }
                }
            }
            let db = open_or_init_db(&mut dev).unwrap();
            let mut out = vec![(DbRecord::empty(), 0i64); top_k.max(1)];
            let (kept, total) = QueryProcessor::top_k_vectors_into(
                &db,
                &dev,
                Some(table.as_bytes()),
                qvec,
                max_ep,
                &mut out,
            )
            .unwrap();
            let show = kept.min(top_k);
            for (rank, (rec, dot)) in out[..show].iter().enumerate() {
                println!(
                    "#{rank} dot={:<8} id={} {}.{} vec={:?} | {}",
                    dot,
                    rec.id,
                    String::from_utf8_lossy(rec.table_bytes()),
                    String::from_utf8_lossy(rec.key_bytes()),
                    rec.vector,
                    String::from_utf8_lossy(rec.value_bytes())
                );
            }
            println!("Returned top {} of {} vector match(es)", show, total);
        }
        _ => {
            eprintln!("Unknown command: {}", cmd);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_block_device_and_cow_vfs_roundtrip() {
        let tmp = std::env::temp_dir().join("abantofs_cli_test.img");
        {
            let mut f = File::create(&tmp).unwrap();
            let zero_img = vec![0u8; 64 * 512];
            f.write_all(&zero_img).unwrap();
        }
        let mut dev = FileBlockDevice::open(&tmp).unwrap();
        let mut vfs = CowVfs::format(&mut dev, 8).unwrap();
        vfs.write_file(&mut dev, b"/covenant.txt", b"2426 CE Eternity").unwrap();
        vfs.take_snapshot(&mut dev, b"v1").unwrap();
        vfs.write_file(&mut dev, b"/covenant.txt", b"OVERWRITTEN").unwrap();
        vfs.rollback_snapshot(&mut dev, b"v1").unwrap();

        let remount = CowVfs::mount(&dev, 8).unwrap();
        let mut out = [0u8; 128];
        let n = remount.read_file(&dev, b"/covenant.txt", &mut out).unwrap();
        assert_eq!(&out[..n], b"2426 CE Eternity");
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_file_block_device_persistent_db_and_sql_vector_query() {
        let tmp = std::env::temp_dir().join("abantofs_cli_db_test.img");
        {
            let mut f = File::create(&tmp).unwrap();
            let zero_img = vec![0u8; 64 * 512];
            f.write_all(&zero_img).unwrap();
        }
        let mut dev = FileBlockDevice::open(&tmp).unwrap();
        let mut db = PersistentDatabase::format(&mut dev, 8).unwrap();
        db.put(
            &mut dev,
            ModelRecordKind::RelationalRow,
            b"users",
            b"u1",
            br#"{"name":"Abanto","role":"admin"}"#,
            [10, 20, 30, 40],
            100,
        )
        .unwrap();
        db.put(
            &mut dev,
            ModelRecordKind::VectorEmbedding,
            b"users",
            b"u2",
            br#"{"name":"Guest","role":"viewer"}"#,
            [1, 2, 3, 4],
            40,
        )
        .unwrap();

        let remount = PersistentDatabase::mount(&dev, 8).unwrap();
        let mut out = [DbRecord::empty(); 16];
        let (n, total) = QueryProcessor::eval_sql_like_into(
            &remount,
            &dev,
            b"SELECT * FROM users WHERE score >= 50 AND value LIKE '%admin%'",
            &mut out,
        )
        .unwrap();
        assert_eq!(n, 1);
        assert_eq!(total, 1);
        assert_eq!(out[0].key_bytes(), b"u1");

        let mut vec_out = [(DbRecord::empty(), 0i64); 8];
        let (vn, vtotal) =
            QueryProcessor::top_k_vectors_into(&remount, &dev, Some(b"users"), [10, 20, 30, 40], None, &mut vec_out)
                .unwrap();
        assert_eq!(vn, 2);
        assert_eq!(vtotal, 2);
        assert_eq!(vec_out[0].0.key_bytes(), b"u1");
        let _ = std::fs::remove_file(&tmp);
    }
}
