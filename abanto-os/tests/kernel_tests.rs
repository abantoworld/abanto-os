#[test]
fn test_abantofs_integrity() {
    assert_eq!(abantofs::AFS_V24_MAGIC, 0xAF24_0001);
    let sig = abantofs::ars_compute_signature(1, abantofs::ARS_RIGHT_READ, 1);
    let token = abantofs::ArsSecuraToken { object_id: 1, rights_mask: abantofs::ARS_RIGHT_READ, generation: 1, signature: sig };
    assert_eq!(abantofs::ars_resolve_path("[ARS].CORE.KERNEL", &token), Ok(0x01));

    // Test ARS v1.2 subsystems
    let mut dyn_ns = abantofs::ArsDynamicNamespaceEngine::new();
    assert_eq!(dyn_ns.register(100, b"CUSTOM"), Ok(()));

    let index_eng = abantofs::ArsIntelligentIndexingEngine::new();
    assert_eq!(index_eng.lookup(42), None);

    let mut graph = abantofs::ArsGlobalObjectGraph::new();
    graph.link(1, 2);
    assert_eq!(graph.count, 1);

    let mut snap = abantofs::ArsSnapshotManager::new();
    assert!(snap.create_snapshot() > 1);

    let mut cons = abantofs::ArsConsistencyEngine::new();
    assert!(cons.self_heal() > 0);

    let mut evt = abantofs::ArsEventNotificationEngine::new();
    evt.emit_event(1);
    assert_eq!(evt.event_count, 1);
}
