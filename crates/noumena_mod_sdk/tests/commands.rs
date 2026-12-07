use noumena_mod_sdk::{
    ComponentId, Coord, EntityId, FaultCode,
    abi::{Command, Commands, commands_wire_len, encode_commands},
};

#[test]
fn commands_round_trip_in_order_and_despawn_matches_fixture() {
    let entity = EntityId::new(0x102).unwrap();
    let component = ComponentId(0);
    let commands = [
        Command::Spawn {
            component,
            payload: b"spawn",
        },
        Command::Put {
            entity,
            component,
            payload: b"set",
        },
        Command::Remove { entity, component },
        Command::Terrain {
            position: Coord { x: -1, y: 3, z: 42 },
            tile: 0x1000,
        },
        Command::Event {
            topic: 0x1234,
            payload: b"event",
        },
        Command::Despawn { entity },
    ];
    let bytes = encode_commands(&commands).unwrap();
    for n in 0..=commands.len() {
        let encoded = encode_commands(&commands[..n]).unwrap();
        assert_eq!(commands_wire_len(&commands[..n]), encoded.len());
    }
    assert_eq!(
        Commands::decode(&bytes).unwrap().iter().collect::<Vec<_>>(),
        commands
    );
    assert_eq!(
        encode_commands(&commands[5..]).unwrap(),
        b"NC01\x01\0\0\0\x02\x02\x01\0\0\0\0\0\0"
    );
    for n in 0..bytes.len() {
        assert!(Commands::decode(&bytes[..n]).is_err());
    }
    let mut extra = bytes;
    extra.push(0);
    assert!(Commands::decode(&extra).is_err());
}
#[test]
fn rejects_bad_counts_tags_ids_and_payload_lengths() {
    for (bytes, code) in [
        (&b"NC01\xff\xff\xff\xff"[..], FaultCode::Limit),
        (&b"NC01\x01\0\0\0\xff"[..], FaultCode::Malformed),
        (
            &b"NC01\x01\0\0\0\x02\0\0\0\0\0\0\0\0"[..],
            FaultCode::InvalidId,
        ),
        (
            &b"NC01\x01\0\0\0\x01\0\0\0\0\xff\xff\xff\xff"[..],
            FaultCode::Malformed,
        ),
    ] {
        assert_eq!(Commands::decode(bytes).unwrap_err().code, code);
    }
    assert!(
        encode_commands(&[Command::Despawn {
            entity: EntityId::START
        }])
        .is_err()
    );
    assert!(
        encode_commands(&[Command::Spawn {
            component: ComponentId(0),
            payload: &vec![0; 4 << 20]
        }])
        .is_err()
    );
}
