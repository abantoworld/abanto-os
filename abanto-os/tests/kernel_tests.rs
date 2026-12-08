#[test]
fn test_abantofs_integrity() {
    assert_eq!(abantofs::AFS_V24_MAGIC, 0xAF24_0001);
    let sig = abantofs::ars_compute_signature(1, 1, 1);
    let token = abantofs::ArsSecuraToken { object_id: 1, rights_mask: 1, generation: 1, signature: sig };
    assert_eq!(abantofs::ars_resolve_path("[ARS].CORE.KERNEL", &token), Ok(0x01));
    assert_eq!(abantofs::ars_parse_path("/CORE/KERNEL"), Err(abantofs::ArsError::InvalidRoot));
}
