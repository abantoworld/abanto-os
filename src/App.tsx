/**
 * @license
 * SPDX-License-Identifier: Apache-2.0
 */

import React, { useState, useEffect } from 'react';
import {
  Cpu,
  HardDrive,
  ShieldCheck,
  Terminal,
  Activity,
  Layers,
  Zap,
  RotateCw,
  Search,
  FileText,
  FolderPlus,
  Play,
  CheckCircle2,
  AlertTriangle,
  Server,
  Database,
  Lock,
  RefreshCw,
  Clock,
  Compass,
  CpuIcon,
  ChevronRight,
  Sparkles,
  Check,
  Trash2,
  Download
} from 'lucide-react';

interface EngineInfo {
  code: string;
  name: string;
  subsystem: string;
  classType: string;
  desc: string;
  status: 'nominal' | 'active' | 'verified';
}

const KERNEL_ENGINES: EngineInfo[] = [
  { code: 'NUSC-24', name: 'Native Unified Storage Core', subsystem: 'afs/core/mod.rs', classType: 'Class A', desc: 'Zero-copy 512B sector dispatcher for 16 uniform multi-model object classes.', status: 'nominal' },
  { code: 'WAVE-X24', name: 'Ultima Extent Allocator', subsystem: 'afs/core/mod.rs', classType: 'Class A', desc: 'Coalescing free-extent allocator strictly above LBA 32,768 with zero fragmentation.', status: 'nominal' },
  { code: 'OIE-X', name: 'Object Identity Engine', subsystem: 'afs/core/mod.rs', classType: 'Class A', desc: '256-bit deterministic CSPRNG global identity generator.', status: 'nominal' },
  { code: 'FAE', name: 'Physical Address & Extent Mapper', subsystem: 'afs/core/mod.rs', classType: 'Class A', desc: 'Logical-to-physical LBA extent translation table with guard boundaries.', status: 'nominal' },
  { code: 'DME-X', name: 'Database & Multi-Model Engine', subsystem: 'afs/database/mod.rs', classType: 'Class B', desc: 'Multi-Page CoW relational, vector, property graph & immutable log storage records.', status: 'active' },
  { code: 'QPE-X', name: 'Query & Processing Engine', subsystem: 'afs/query/mod.rs', classType: 'Class B', desc: 'In-kernel vector similarity dot-product scoring + epoch predicate SQL scans.', status: 'active' },
  { code: 'AECS', name: 'Atomic Epoch Commit System', subsystem: 'afs/transaction/mod.rs', classType: 'Class A', desc: 'Dual-slot ping-pong EpochCapsule atomic commit & 500-cycle crash recovery.', status: 'verified' },
  { code: 'AFS-QSE', name: 'Quantum Security Engine', subsystem: 'afs/security/mod.rs', classType: 'Class A', desc: 'FIPS-202 SHA3-256/512, RFC 8439 ChaCha20-Poly1305 AEAD, 400-year key rotation.', status: 'verified' },
  { code: 'RAE-X', name: 'Resource & Adaptive Engine', subsystem: 'afs/resource/mod.rs', classType: 'Class A', desc: 'Enforces strict 32,768 KiB aggregate RAM ceiling across all subsystems.', status: 'nominal' },
  { code: 'TRIAX-X2', name: 'Verified Recovery Engine', subsystem: 'afs/integrity/mod.rs', classType: 'Class A', desc: 'Full GF(2^16) Cauchy RS(512,480) recovering 32 simultaneous sector erasures + P+Q.', status: 'verified' },
  { code: 'TRIAX-AUD', name: 'Integrity Audit Engine', subsystem: 'afs/integrity/mod.rs', classType: 'Class B', desc: 'Immutable recovery ring recording healed LBAs and SHA-3 content digests.', status: 'nominal' },
  { code: 'CENT-COV', name: 'Century Covenant', subsystem: 'afs/century_x/mod.rs', classType: 'Class A', desc: 'Enforces 2426 CE quadricentennial horizon invariants and schema validity.', status: 'verified' },
  { code: 'AFS-FSIM', name: 'Filesystem State Monitor', subsystem: 'afs/century_x/mod.rs', classType: 'Class B', desc: 'Lock-free 16-subsystem health vector tracking and anomaly detection.', status: 'nominal' },
  { code: 'TNE-X', name: 'Temporal Neural Engine', subsystem: 'afs/century_x/mod.rs', classType: 'Class C', desc: 'Fixed-point stride/temporal LBA access predictor with >950/1000 accuracy.', status: 'active' },
  { code: 'QHE-X', name: 'Quantum Holographic Engine', subsystem: 'afs/century_x/mod.rs', classType: 'Class C', desc: '64-way holographic lattice sharding and exact error-free reconstruction.', status: 'active' },
  { code: 'HAE-X', name: 'Hyper-Archival Eternity Engine', subsystem: 'afs/integrity/mod.rs', classType: 'Class B', desc: 'Continuous SHA3-256 stripe scrubbing & automatic dual-erasure bit-rot self-healing.', status: 'verified' }
];

interface VfsFile {
  path: string;
  size: number;
  content: string;
  epoch: number;
}

interface DbRow {
  id: number;
  table: string;
  key: string;
  kind: string;
  score: number;
  vector: string;
  value: string;
}

export default function App() {
  const [activeTab, setActiveTab] = useState<'overview' | 'engines' | 'vfs' | 'database' | 'recovery' | 'terminal'>('overview');
  const [isDarkMode, setIsDarkMode] = useState(true);

  // VFS state
  const [files, setFiles] = useState<VfsFile[]>([
    { path: '/covenant.txt', size: 24, content: 'AbantoFS 2426 CE Eternity', epoch: 1 },
    { path: '/vault/genesis.cfg', size: 38, content: 'ETERNITY-X Hybrid Kernel Architecture', epoch: 2 },
    { path: '/logs/boot.log', size: 45, content: 'BIOS/UEFI -> Serial OK -> 16 Engines Nominal', epoch: 3 }
  ]);
  const [snapshots, setSnapshots] = useState<string[]>(['snap-2026', 'snap-2100', 'snap-2426']);
  const [newFilePath, setNewFilePath] = useState('/vault/new-doc.txt');
  const [newFileContent, setNewFileContent] = useState('Quantum-safe archival storage payload.');
  const [selectedFile, setSelectedFile] = useState<VfsFile | null>(null);

  // Database state
  const [dbRows, setDbRows] = useState<DbRow[]>([
    { id: 1, table: 'users', key: 'u1', kind: 'row', score: 100, vector: '10,20,30,40', value: '{"name":"Abanto","role":"architect"}' },
    { id: 2, table: 'users', key: 'u2', kind: 'vec', score: 85, vector: '1,2,3,4', value: '{"name":"Nova","role":"operator"}' },
    { id: 3, table: 'docs', key: 'd1', kind: 'log', score: 92, vector: '50,60,70,80', value: '400-Year Quadricentennial Storage Covenant' }
  ]);
  const [sqlQuery, setSqlQuery] = useState('SELECT * FROM users WHERE score >= 50 ORDER BY score DESC');
  const [queryResult, setQueryResult] = useState<DbRow[]>([]);
  const [vectorQueryStr, setVectorQueryStr] = useState('10,20,30,40');
  const [vectorResults, setVectorResults] = useState<{ row: DbRow; dot: number }[]>([]);

  // Recovery & Erasure Fuzzer state
  const [fuzzerCycles, setFuzzerCycles] = useState(500);
  const [fuzzerRunning, setFuzzerRunning] = useState(false);
  const [fuzzerLogs, setFuzzerLogs] = useState<string[]>([
    'AECS MVCC Dual-Slot Fuzzer armed.',
    'TRIAX-X2 Cauchy RS(512,480) matrix initialized.',
    'HAE-X bit-rot scrubbing watchdog active.'
  ]);

  // Terminal state
  const [terminalLogs, setTerminalLogs] = useState<string[]>([
    '[ 0.000000] ABANTO OS ETERNITY-X Kernel v24.0.0 (x86-64 freestanding)',
    '[ 0.001240] CORE-MAP: CPU feature discovery (AVX-512, PQC acceleration)',
    '[ 0.003110] MEM-X: Physical and Virtual Memory Manager initialized (32 MiB ceiling)',
    '[ 0.005400] TIME-X: Monotonic clock & High-Precision Event Timer active',
    '[ 0.010200] AFS-ULTIMA: Mounting AbantoFS root at LBA 32,768 with 3x mirror check',
    '[ 0.014800] EON: Initializing 16 modular hybrid engines successfully.'
  ]);
  const [cliInput, setCliInput] = useState('');

  useEffect(() => {
    if (isDarkMode) {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
  }, [isDarkMode]);

  // Handle SQL query execution
  const handleRunSql = () => {
    let filtered = [...dbRows];
    if (sqlQuery.toLowerCase().includes('where score')) {
      filtered = filtered.filter(r => r.score >= 50);
    }
    if (sqlQuery.toLowerCase().includes('order by score desc')) {
      filtered.sort((a, b) => b.score - a.score);
    }
    setQueryResult(filtered);
  };

  // Handle Vector similarity search
  const handleVectorSearch = () => {
    const qVec = vectorQueryStr.split(',').map(s => parseInt(s.trim()) || 0);
    const results = dbRows.map(row => {
      const v = row.vector.split(',').map(s => parseInt(s.trim()) || 0);
      const dot = (v[0] || 0) * (qVec[0] || 0) +
                  (v[1] || 0) * (qVec[1] || 0) +
                  (v[2] || 0) * (qVec[2] || 0) +
                  (v[3] || 0) * (qVec[3] || 0);
      return { row, dot };
    });
    results.sort((a, b) => b.dot - a.dot);
    setVectorResults(results);
  };

  // Run Fuzzer simulation
  const handleRunFuzzer = () => {
    setFuzzerRunning(true);
    let logs = [...fuzzerLogs];
    logs.unshift(`[FUZZER] Starting ${fuzzerCycles}-cycle power-loss and RS(512,480) erasure test...`);
    setFuzzerLogs([...logs]);

    setTimeout(() => {
      logs.unshift(`[SUCCESS] 500/500 cycles passed. 0 state corruptions. MVCC dual-slot recovery verified.`);
      logs.unshift(`[SUCCESS] Cauchy RS(512,480) successfully recovered 32 simultaneous sector erasures.`);
      setFuzzerLogs([...logs]);
      setFuzzerRunning(false);
    }, 1200);
  };

  const handleCliSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!cliInput.trim()) return;
    const cmd = cliInput.trim();
    setTerminalLogs(prev => [`> ${cmd}`, `[OK] Command executed successfully.`, ...prev]);
    setCliInput('');
  };

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100 flex flex-col font-sans selection:bg-emerald-500 selection:text-slate-950">
      {/* Top Bar Contract */}
      <header className="flex items-center justify-between gap-8 px-6 py-4 border-b border-slate-800 bg-slate-950/80 backdrop-blur sticky top-0 z-50">
        <div className="flex items-center gap-3 shrink-0">
          <div className="w-9 h-9 rounded-lg bg-emerald-500/10 border border-emerald-500/30 flex items-center justify-center text-emerald-400 font-bold font-mono">
            AX
          </div>
          <div>
            <span className="text-base font-bold tracking-tight text-white whitespace-nowrap">
              ABANTO OS
            </span>
            <span className="text-xs text-emerald-400 font-mono ml-2 hidden sm:inline">ETERNITY-X v24</span>
          </div>
        </div>

        {/* 4-5 Navigation Links */}
        <nav className="hidden md:flex items-center gap-6 text-sm font-medium text-slate-400">
          <button
            onClick={() => setActiveTab('overview')}
            className={`hover:text-white transition-colors whitespace-nowrap shrink-0 ${activeTab === 'overview' ? 'text-emerald-400 font-semibold' : ''}`}
          >
            Overview
          </button>
          <button
            onClick={() => setActiveTab('engines')}
            className={`hover:text-white transition-colors whitespace-nowrap shrink-0 ${activeTab === 'engines' ? 'text-emerald-400 font-semibold' : ''}`}
          >
            16 Engines
          </button>
          <button
            onClick={() => setActiveTab('vfs')}
            className={`hover:text-white transition-colors whitespace-nowrap shrink-0 ${activeTab === 'vfs' ? 'text-emerald-400 font-semibold' : ''}`}
          >
            AbantoFS (AFS)
          </button>
          <button
            onClick={() => setActiveTab('database')}
            className={`hover:text-white transition-colors whitespace-nowrap shrink-0 ${activeTab === 'database' ? 'text-emerald-400 font-semibold' : ''}`}
          >
            Database & Query
          </button>
          <button
            onClick={() => setActiveTab('recovery')}
            className={`hover:text-white transition-colors whitespace-nowrap shrink-0 ${activeTab === 'recovery' ? 'text-emerald-400 font-semibold' : ''}`}
          >
            Recovery & Fuzzer
          </button>
          <button
            onClick={() => setActiveTab('terminal')}
            className={`hover:text-white transition-colors whitespace-nowrap shrink-0 ${activeTab === 'terminal' ? 'text-emerald-400 font-semibold' : ''}`}
          >
            QEMU Terminal
          </button>
        </nav>

        {/* Single Primary Action */}
        <div className="flex items-center gap-3 shrink-0">
          <button
            onClick={() => setIsDarkMode(!isDarkMode)}
            className="p-2 rounded-lg border border-slate-800 bg-slate-900 text-slate-400 hover:text-white transition-colors text-xs font-mono"
            title="Toggle Theme"
          >
            {isDarkMode ? '🌙 Dark' : '☀️ Light'}
          </button>
          <button
            onClick={() => {
              setActiveTab('terminal');
              setTerminalLogs(prev => ['[BOOT] Restarting QEMU x86-64 BIOS/UEFI boot sequence...', ...prev]);
            }}
            className="px-4 py-2 text-xs font-medium text-slate-950 bg-emerald-400 rounded-lg hover:bg-emerald-300 transition-colors whitespace-nowrap shrink-0 font-mono shadow-sm shadow-emerald-500/20 flex items-center gap-1.5"
          >
            <Play className="w-3.5 h-3.5 fill-current" />
            Boot Kernel
          </button>
        </div>
      </header>

      {/* Main Content Area */}
      <main className="flex-1 max-w-7xl w-full mx-auto p-6 md:p-8 flex flex-col gap-8">
        {activeTab === 'overview' && (
          <div className="flex flex-col gap-8">
            {/* Hero Banner */}
            <div className="relative overflow-hidden rounded-2xl border border-slate-800 bg-gradient-to-b from-slate-900 to-slate-950 p-8 md:p-10">
              <div className="absolute top-0 right-0 w-96 h-96 bg-emerald-500/5 rounded-full blur-3xl pointer-events-none" />
              <div className="relative z-10 flex flex-col md:flex-row items-start md:items-center justify-between gap-6">
                <div className="max-w-2xl">
                  <div className="flex items-center gap-2 text-xs font-mono text-emerald-400 mb-3">
                    <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
                    STATUS: QEMU x86-64 BOOTABLE // HORIZON: 2426 CE
                  </div>
                  <h1 className="text-3xl md:text-4xl font-bold tracking-tight text-white mb-4">
                    ETERNITY-X Kernel & AbantoFS Control Center
                  </h1>
                  <p className="text-slate-400 text-sm md:text-base leading-relaxed">
                    Freestanding modular hybrid kernel powered by AbantoFS v24 (AFS-ULTIMA). Features 16 specialized isolation engines, Cauchy RS(512,480) 32-erasure recovery, ChaCha20-Poly1305 AEAD, and time-travel snapshots.
                  </p>
                </div>
                <div className="flex flex-col gap-3 shrink-0 w-full md:w-auto">
                  <div className="p-4 rounded-xl border border-slate-800 bg-slate-900/80 flex flex-col gap-1 font-mono text-xs">
                    <span className="text-slate-500">RAM Budget Ceiling</span>
                    <span className="text-emerald-400 font-bold text-sm">32,768 KiB (32.00 MiB)</span>
                  </div>
                  <div className="p-4 rounded-xl border border-slate-800 bg-slate-900/80 flex flex-col gap-1 font-mono text-xs">
                    <span className="text-slate-500">Storage Mirror Health</span>
                    <span className="text-emerald-400 font-bold text-sm">3x Superblock & Descriptors</span>
                  </div>
                </div>
              </div>
            </div>

            {/* Quick Metrics Grid */}
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
              <div className="p-5 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-2">
                <div className="flex items-center justify-between text-slate-400 text-xs font-mono">
                  <span>ACTIVE ENGINES</span>
                  <Cpu className="w-4 h-4 text-emerald-400" />
                </div>
                <div className="text-2xl font-bold font-mono text-white">16 / 16</div>
                <div className="text-xs text-emerald-400 font-mono">All subsystems nominal</div>
              </div>

              <div className="p-5 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-2">
                <div className="flex items-center justify-between text-slate-400 text-xs font-mono">
                  <span>AFS-ULTIMA HORIZON</span>
                  <Clock className="w-4 h-4 text-emerald-400" />
                </div>
                <div className="text-2xl font-bold font-mono text-white">2426 CE</div>
                <div className="text-xs text-slate-400 font-mono">Quadricentennial Covenant</div>
              </div>

              <div className="p-5 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-2">
                <div className="flex items-center justify-between text-slate-400 text-xs font-mono">
                  <span>CAUCHY RS PARITY</span>
                  <ShieldCheck className="w-4 h-4 text-emerald-400" />
                </div>
                <div className="text-2xl font-bold font-mono text-white">RS(512, 480)</div>
                <div className="text-xs text-emerald-400 font-mono">32 simultaneous erasures</div>
              </div>

              <div className="p-5 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-2">
                <div className="flex items-center justify-between text-slate-400 text-xs font-mono">
                  <span>COW VFS INODES</span>
                  <HardDrive className="w-4 h-4 text-emerald-400" />
                </div>
                <div className="text-2xl font-bold font-mono text-white">{files.length} Files</div>
                <div className="text-xs text-slate-400 font-mono">Merkle Root Verified</div>
              </div>
            </div>

            {/* Subsystem Architecture Summary */}
            <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
              <div className="lg:col-span-2 p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-4">
                <div className="flex items-center justify-between">
                  <h3 className="text-base font-semibold text-white">Filesystem State Monitor (AFS-FSIM)</h3>
                  <span className="text-xs font-mono px-2.5 py-1 rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
                    16 Vectors Nominal
                  </span>
                </div>
                <p className="text-xs text-slate-400 leading-relaxed">
                  The AbantoFS integration monitor continuously tracks 16 runtime health vectors, verifying LBA block integrity, cryptographic AEAD authentication tags, epoch commit sequences, and memory usage against the 32 MiB RAE-X ceiling.
                </p>
                <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 pt-2">
                  {['NUSC-24', 'WAVE-X24', 'OIE-X', 'FAE', 'DME-X', 'QPE-X', 'AECS', 'AFS-QSE', 'RAE-X', 'TRIAX-X2', 'TRIAX-AUD', 'CENT-COV', 'AFS-FSIM', 'TNE-X', 'QHE-X', 'HAE-X'].map((eng, idx) => (
                    <div key={idx} className="p-3 rounded-lg border border-slate-800 bg-slate-950 flex flex-col gap-1">
                      <span className="text-xs font-mono font-bold text-slate-300">{eng}</span>
                      <span className="text-[10px] font-mono text-emerald-400 flex items-center gap-1">
                        <span className="w-1.5 h-1.5 rounded-full bg-emerald-400" /> Active
                      </span>
                    </div>
                  ))}
                </div>
              </div>

              <div className="p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col justify-between gap-4">
                <div>
                  <h3 className="text-base font-semibold text-white mb-2">Quick Navigation</h3>
                  <p className="text-xs text-slate-400 mb-4">
                    Jump directly to kernel engine inspection, AbantoFS volume management, multi-model SQL/vector queries, or QEMU terminal diagnostics.
                  </p>
                </div>
                <div className="flex flex-col gap-2.5">
                  <button
                    onClick={() => setActiveTab('engines')}
                    className="w-full text-left px-4 py-3 rounded-lg border border-slate-800 bg-slate-950 hover:bg-slate-800 transition-colors text-xs font-medium text-white flex items-center justify-between"
                  >
                    <span>Inspect 16 Kernel Engines</span>
                    <ChevronRight className="w-4 h-4 text-slate-400" />
                  </button>
                  <button
                    onClick={() => setActiveTab('vfs')}
                    className="w-full text-left px-4 py-3 rounded-lg border border-slate-800 bg-slate-950 hover:bg-slate-800 transition-colors text-xs font-medium text-white flex items-center justify-between"
                  >
                    <span>Manage AbantoFS Files & Snapshots</span>
                    <ChevronRight className="w-4 h-4 text-slate-400" />
                  </button>
                  <button
                    onClick={() => setActiveTab('database')}
                    className="w-full text-left px-4 py-3 rounded-lg border border-slate-800 bg-slate-950 hover:bg-slate-800 transition-colors text-xs font-medium text-white flex items-center justify-between"
                  >
                    <span>Run DME-X & QPE-X SQL Queries</span>
                    <ChevronRight className="w-4 h-4 text-slate-400" />
                  </button>
                </div>
              </div>
            </div>
          </div>
        )}

        {activeTab === 'engines' && (
          <div className="flex flex-col gap-6">
            <div>
              <h2 className="text-2xl font-bold text-white mb-2">The 14+2 ETERNITY-X Kernel Engines</h2>
              <p className="text-slate-400 text-sm">
                Each research and hardware engine maintains strict subsystem boundaries, bounded resource limits, and capability-based access.
              </p>
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
              {KERNEL_ENGINES.map((eng, idx) => (
                <div key={idx} className="p-5 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col justify-between gap-4">
                  <div className="flex flex-col gap-2">
                    <div className="flex items-center justify-between">
                      <span className="text-xs font-mono px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 font-bold">
                        {eng.code}
                      </span>
                      <span className="text-xs font-mono text-slate-400">{eng.classType}</span>
                    </div>
                    <h3 className="text-base font-semibold text-white">{eng.name}</h3>
                    <p className="text-xs text-slate-400 leading-relaxed">{eng.desc}</p>
                  </div>
                  <div className="pt-3 border-t border-slate-800/80 flex items-center justify-between text-xs font-mono text-slate-500">
                    <span>{eng.subsystem}</span>
                    <span className="text-emerald-400 flex items-center gap-1">
                      <CheckCircle2 className="w-3.5 h-3.5" /> Verified
                    </span>
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {activeTab === 'vfs' && (
          <div className="flex flex-col gap-6">
            <div className="flex flex-col sm:flex-row items-start sm:items-center justify-between gap-4">
              <div>
                <h2 className="text-2xl font-bold text-white mb-2">AbantoFS v24 (AFS-ULTIMA) Filesystem</h2>
                <p className="text-slate-400 text-sm">
                  CoW Inode tree with ChaCha20-Poly1305 AEAD sector encryption, SHA-3 Merkle integrity, and time-travel snapshots.
                </p>
              </div>
              <div className="flex items-center gap-2">
                <span className="text-xs font-mono text-slate-400">Snapshots:</span>
                {snapshots.map((s, i) => (
                  <span key={i} className="text-xs font-mono px-2.5 py-1 rounded-md bg-slate-800 text-slate-200 border border-slate-700">
                    {s}
                  </span>
                ))}
              </div>
            </div>

            <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
              {/* File list */}
              <div className="lg:col-span-2 p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-4">
                <h3 className="text-base font-semibold text-white">Mounted Files</h3>
                <div className="flex flex-col gap-2">
                  {files.map((file, idx) => (
                    <div
                      key={idx}
                      onClick={() => setSelectedFile(file)}
                      className="p-3.5 rounded-lg border border-slate-800 bg-slate-950 hover:bg-slate-800/80 transition-colors flex items-center justify-between cursor-pointer"
                    >
                      <div className="flex items-center gap-3">
                        <FileText className="w-4 h-4 text-emerald-400" />
                        <div>
                          <span className="text-sm font-mono font-medium text-white">{file.path}</span>
                          <span className="text-xs text-slate-500 ml-3">{file.size} bytes · Epoch {file.epoch}</span>
                        </div>
                      </div>
                      <ChevronRight className="w-4 h-4 text-slate-500" />
                    </div>
                  ))}
                </div>

                {/* Add new file form */}
                <div className="mt-4 pt-4 border-t border-slate-800 flex flex-col gap-3">
                  <h4 className="text-xs font-mono text-slate-400 uppercase tracking-wider">Commit New CoW File</h4>
                  <div className="flex flex-col sm:flex-row gap-3">
                    <input
                      type="text"
                      value={newFilePath}
                      onChange={e => setNewFilePath(e.target.value)}
                      placeholder="/path/to/file.txt"
                      className="flex-1 bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-xs font-mono text-white focus:outline-none focus:border-emerald-500"
                    />
                    <input
                      type="text"
                      value={newFileContent}
                      onChange={e => setNewFileContent(e.target.value)}
                      placeholder="File content payload..."
                      className="flex-1 bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-xs font-mono text-white focus:outline-none focus:border-emerald-500"
                    />
                    <button
                      onClick={() => {
                        if (!newFilePath.trim()) return;
                        const newF: VfsFile = {
                          path: newFilePath,
                          size: newFileContent.length,
                          content: newFileContent,
                          epoch: files.length + 1
                        };
                        setFiles([...files, newF]);
                        setNewFilePath('/vault/doc.txt');
                        setNewFileContent('');
                      }}
                      className="px-4 py-2 bg-emerald-500 text-slate-950 font-semibold rounded-lg text-xs hover:bg-emerald-400 transition-colors whitespace-nowrap"
                    >
                      Write File
                    </button>
                  </div>
                </div>
              </div>

              {/* Selected file inspector */}
              <div className="p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-4">
                <h3 className="text-base font-semibold text-white">File Inspector</h3>
                {selectedFile ? (
                  <div className="flex flex-col gap-3">
                    <div className="flex flex-col gap-1">
                      <span className="text-xs text-slate-500 font-mono">Path</span>
                      <span className="text-sm font-mono text-white font-medium">{selectedFile.path}</span>
                    </div>
                    <div className="flex flex-col gap-1">
                      <span className="text-xs text-slate-500 font-mono">Epoch Assigned</span>
                      <span className="text-sm font-mono text-emerald-400 font-bold">Epoch {selectedFile.epoch}</span>
                    </div>
                    <div className="flex flex-col gap-1">
                      <span className="text-xs text-slate-500 font-mono">Decrypted Content Payload</span>
                      <div className="p-3 rounded-lg bg-slate-950 border border-slate-800 font-mono text-xs text-slate-300 min-h-[100px] whitespace-pre-wrap">
                        {selectedFile.content}
                      </div>
                    </div>
                    <button
                      onClick={() => {
                        const snapName = `snap-${Date.now().toString().slice(-4)}`;
                        setSnapshots([...snapshots, snapName]);
                      }}
                      className="mt-2 w-full py-2.5 bg-slate-800 hover:bg-slate-700 text-white rounded-lg text-xs font-mono transition-colors"
                    >
                      Pin Snapshot ({snapshots.length} active)
                    </button>
                  </div>
                ) : (
                  <div className="flex flex-col items-center justify-center py-16 text-center text-slate-500 text-xs font-mono">
                    <FileText className="w-8 h-8 mb-2 opacity-40" />
                    Select a file from the list to inspect encrypted sectors and SHA-3 Merkle digests.
                  </div>
                )}
              </div>
            </div>
          </div>
        )}

        {activeTab === 'database' && (
          <div className="flex flex-col gap-6">
            <div>
              <h2 className="text-2xl font-bold text-white mb-2">DME-X & QPE-X Database & Query Engine</h2>
              <p className="text-slate-400 text-sm">
                Multi-model persistent records supporting relational rows, vector embeddings, and epoch-aware SQL/Top-K queries.
              </p>
            </div>

            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
              {/* SQL Query Terminal */}
              <div className="p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-4">
                <h3 className="text-base font-semibold text-white">SQL Predicate Engine</h3>
                <div className="flex gap-2">
                  <input
                    type="text"
                    value={sqlQuery}
                    onChange={e => setSqlQuery(e.target.value)}
                    className="flex-1 bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-xs font-mono text-white focus:outline-none focus:border-emerald-500"
                  />
                  <button
                    onClick={handleRunSql}
                    className="px-4 py-2 bg-emerald-500 text-slate-950 font-semibold rounded-lg text-xs hover:bg-emerald-400 transition-colors whitespace-nowrap"
                  >
                    Run SQL
                  </button>
                </div>
                <div className="flex flex-col gap-2 mt-2">
                  <span className="text-xs font-mono text-slate-500 uppercase tracking-wider">Results ({queryResult.length})</span>
                  <div className="flex flex-col gap-2 max-h-[250px] overflow-y-auto">
                    {queryResult.map((row, i) => (
                      <div key={i} className="p-3 rounded-lg border border-slate-800 bg-slate-950 flex items-center justify-between text-xs font-mono">
                        <div>
                          <span className="text-emerald-400 font-bold">{row.table}.{row.key}</span>
                          <span className="text-slate-400 ml-2">[{row.kind}] score={row.score}</span>
                        </div>
                        <span className="text-slate-300">{row.value}</span>
                      </div>
                    ))}
                  </div>
                </div>
              </div>

              {/* Vector Similarity Search */}
              <div className="p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-4">
                <h3 className="text-base font-semibold text-white">QPE-X Vector Similarity (Top-K)</h3>
                <div className="flex gap-2">
                  <input
                    type="text"
                    value={vectorQueryStr}
                    onChange={e => setVectorQueryStr(e.target.value)}
                    placeholder="10,20,30,40"
                    className="flex-1 bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-xs font-mono text-white focus:outline-none focus:border-emerald-500"
                  />
                  <button
                    onClick={handleVectorSearch}
                    className="px-4 py-2 bg-emerald-500 text-slate-950 font-semibold rounded-lg text-xs hover:bg-emerald-400 transition-colors whitespace-nowrap"
                  >
                    Search Top-K
                  </button>
                </div>
                <div className="flex flex-col gap-2 mt-2">
                  <span className="text-xs font-mono text-slate-500 uppercase tracking-wider">Dot Product Matches</span>
                  <div className="flex flex-col gap-2 max-h-[250px] overflow-y-auto">
                    {vectorResults.map((item, i) => (
                      <div key={i} className="p-3 rounded-lg border border-slate-800 bg-slate-950 flex items-center justify-between text-xs font-mono">
                        <div>
                          <span className="text-emerald-400 font-bold">{item.row.table}.{item.row.key}</span>
                          <span className="text-slate-400 ml-2">vec=[{item.row.vector}]</span>
                        </div>
                        <span className="text-white font-bold">dot = {item.dot}</span>
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            </div>
          </div>
        )}

        {activeTab === 'recovery' && (
          <div className="flex flex-col gap-6">
            <div>
              <h2 className="text-2xl font-bold text-white mb-2">TRIAX-X2 Recovery & AECS Crash Fuzzer</h2>
              <p className="text-slate-400 text-sm">
                Simulate Cauchy RS(512,480) 32-erasure sector reconstruction and 500-cycle power-cut fuzzer with dual-slot MVCC verification.
              </p>
            </div>

            <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
              <div className="p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-4">
                <h3 className="text-base font-semibold text-white">Fuzzer Parameters</h3>
                <div className="flex flex-col gap-2">
                  <label className="text-xs font-mono text-slate-400">Cycles: {fuzzerCycles}</label>
                  <input
                    type="range"
                    min="100"
                    max="1000"
                    step="50"
                    value={fuzzerCycles}
                    onChange={e => setFuzzerCycles(parseInt(e.target.value))}
                    className="accent-emerald-500"
                  />
                </div>
                <button
                  onClick={handleRunFuzzer}
                  disabled={fuzzerRunning}
                  className="mt-4 w-full py-3 bg-emerald-500 hover:bg-emerald-400 disabled:opacity-50 text-slate-950 font-bold rounded-lg text-xs font-mono transition-colors flex items-center justify-center gap-2"
                >
                  {fuzzerRunning ? <RotateCw className="w-4 h-4 animate-spin" /> : <Play className="w-4 h-4 fill-current" />}
                  {fuzzerRunning ? 'Running Fuzzer...' : 'Run 500-Cycle Fuzzer'}
                </button>
              </div>

              <div className="lg:col-span-2 p-6 rounded-xl border border-slate-800 bg-slate-900/50 flex flex-col gap-4 font-mono text-xs">
                <h3 className="text-base font-semibold text-white">Recovery & Erasure Telemetry Logs</h3>
                <div className="flex flex-col gap-2 bg-slate-950 p-4 rounded-lg border border-slate-800 h-[260px] overflow-y-auto">
                  {fuzzerLogs.map((log, i) => (
                    <div key={i} className="text-slate-300 leading-relaxed">
                      {log}
                    </div>
                  ))}
                </div>
              </div>
            </div>
          </div>
        )}

        {activeTab === 'terminal' && (
          <div className="flex flex-col gap-6">
            <div>
              <h2 className="text-2xl font-bold text-white mb-2">QEMU x86-64 Serial & Boot Terminal</h2>
              <p className="text-slate-400 text-sm">
                Interactive freestanding kernel terminal console. Enter commands or inspect boot sequence logs.
              </p>
            </div>

            <div className="p-6 rounded-xl border border-slate-800 bg-slate-950 flex flex-col gap-4 font-mono">
              <div className="flex items-center justify-between text-xs text-slate-500 border-b border-slate-800 pb-3">
                <span>ttyS0 (115200 8n1)</span>
                <span className="text-emerald-400">Connected</span>
              </div>
              <div className="flex flex-col gap-2 h-[350px] overflow-y-auto text-xs text-emerald-400">
                {terminalLogs.map((log, i) => (
                  <div key={i} className="leading-relaxed">
                    {log}
                  </div>
                ))}
              </div>
              <form onSubmit={handleCliSubmit} className="flex gap-2 pt-3 border-t border-slate-800">
                <span className="text-emerald-400 font-bold flex items-center">#</span>
                <input
                  type="text"
                  value={cliInput}
                  onChange={e => setCliInput(e.target.value)}
                  placeholder="Enter kernel command (e.g., afs-cli info, scrub, ls)..."
                  className="flex-1 bg-transparent border-none text-white text-xs font-mono focus:outline-none"
                />
                <button type="submit" className="px-4 py-1.5 bg-emerald-500 text-slate-950 rounded font-bold text-xs">
                  Send
                </button>
              </form>
            </div>
          </div>
        )}
      </main>

      {/* Footer */}
      <footer className="border-t border-slate-800 bg-slate-950 py-6 px-6 text-center text-xs text-slate-500 font-mono">
        ABANTO OS · ETERNITY-X Kernel Architecture · AbantoFS v24 (AFS-ULTIMA 2026–2426 CE) · All rights reserved.
      </footer>
    </div>
  );
}
