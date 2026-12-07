use super::TestPackages;
use noumena_mod_host::storage::{
    ComponentStore, EVENT_OVERHEAD_BYTES, EventLog, RECORD_OVERHEAD_BYTES, Transaction,
};
use noumena_mod_sdk::{
    FaultCode,
    abi::{Command, MAX_COMMANDS, MAX_PACKAGE_COMPONENT_BYTES, MAX_TICK_EVENT_BYTES},
    guest::EventQuery,
};

#[test]
fn enforces_allocator_exhaustion_and_cumulative_command_limit() {
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let note = pkgs.cid("test.base:note");

    let exhausted = ComponentStore::with_last_id(u64::MAX);
    let events = EventLog::new(1);
    let mut tx = Transaction::new(1);
    let err = tx
        .submit(
            &exhausted,
            &events,
            reg,
            &[Command::Spawn {
                component: note,
                payload: b"x",
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::Limit);

    // Cumulative 131,072 commands across two batches succeed; the 131,073rd command faults.
    let mut store = ComponentStore::new();
    let mut seed = Transaction::new(1);
    let e1 = seed
        .submit(
            &store,
            &events,
            reg,
            &[Command::Spawn {
                component: note,
                payload: b"v",
            }],
        )
        .unwrap()
        .spawned[0];
    let mut dummy_events = EventLog::new(1);
    store.commit(
        seed.validate(&store, &dummy_events, reg).unwrap(),
        &mut dummy_events,
    );

    let mut big_tx = Transaction::new(2);
    let half = vec![
        Command::Put {
            entity: e1,
            component: note,
            payload: b"v",
        };
        MAX_COMMANDS / 2
    ];
    big_tx.submit(&store, &dummy_events, reg, &half).unwrap();
    big_tx.submit(&store, &dummy_events, reg, &half).unwrap();
    assert_eq!(big_tx.command_count(), MAX_COMMANDS);
    let err = big_tx
        .submit(
            &store,
            &dummy_events,
            reg,
            &[Command::Put {
                entity: e1,
                component: note,
                payload: b"overflow",
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::Limit);
}

#[test]
fn enforces_persistent_package_storage_and_two_tick_event_retention_across_invocations() {
    let pkgs = TestPackages::new();
    let reg = pkgs.registry();
    let tag = pkgs.cid("test.extra:tag"); // max_bytes = 1024
    let ping = pkgs.eid("test.base:ping");

    let mut store = ComponentStore::new();
    let mut events = EventLog::new(1);

    let payload = [7u8; 1024];
    let per_record = RECORD_OVERHEAD_BYTES + payload.len(); // 1152 bytes
    let fits = MAX_PACKAGE_COMPONENT_BYTES / per_record; // 58,254 records
    let chunk_size = 4096;

    // Repeated invocations fill test.extra up to <= 64 MiB.
    let mut remaining = fits;
    while remaining > 0 {
        let batch_n = remaining.min(chunk_size);
        let cmds = vec![
            Command::Spawn {
                component: tag,
                payload: &payload,
            };
            batch_n
        ];
        let mut tx = Transaction::new(1);
        tx.submit(&store, &events, reg, &cmds).unwrap();
        store.commit(tx.validate(&store, &events, reg).unwrap(), &mut events);
        remaining -= batch_n;
    }
    let committed_bytes = store.package_bytes("test.extra");
    assert_eq!(committed_bytes, fits * per_record);

    // One more record exceeds 64 MiB for test.extra and leaves committed store unchanged.
    let mut over = Transaction::new(1);
    let err = over
        .submit(
            &store,
            &events,
            reg,
            &[Command::Spawn {
                component: tag,
                payload: &payload,
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::Limit);
    assert_eq!(store.package_bytes("test.extra"), committed_bytes);

    // Event log enforces 4 MiB/tick and retains only previous and current ticks.
    let ev_payload = vec![b'e'; 64 * 1024];
    let per_event = EVENT_OVERHEAD_BYTES + ev_payload.len();
    let ev_fits = MAX_TICK_EVENT_BYTES / per_event;
    let mut ev_tx = Transaction::new(1);
    let ev_cmds = vec![
        Command::Event {
            topic: ping,
            payload: &ev_payload,
        };
        ev_fits
    ];
    ev_tx.submit(&store, &events, reg, &ev_cmds).unwrap();
    store.commit(ev_tx.validate(&store, &events, reg).unwrap(), &mut events);
    assert_eq!(events.tick_bytes(1), ev_fits * per_event);

    let mut ev_over = Transaction::new(1);
    let err = ev_over
        .submit(
            &store,
            &events,
            reg,
            &[Command::Event {
                topic: ping,
                payload: &ev_payload,
            }],
        )
        .unwrap_err();
    assert_eq!(err.code, FaultCode::Limit);

    // Advance to tick 2, then tick 3: tick 2 and 3 are retained; tick 1 is evicted.
    events.advance_tick(2);
    assert_eq!(
        events
            .query(
                reg,
                EventQuery {
                    tick: 1,
                    topic: Some(ping),
                    after: 0,
                    limit: 5,
                }
            )
            .unwrap()
            .len(),
        5
    );
    events.advance_tick(3);
    let evicted = events
        .query(
            reg,
            EventQuery {
                tick: 1,
                topic: Some(ping),
                after: 0,
                limit: 5,
            },
        )
        .unwrap_err();
    assert_eq!(evicted.code, FaultCode::Unavailable);
}
