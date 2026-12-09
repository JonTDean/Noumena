//! S03 (physical goods conservation, recipes, stock targets, crops, and spoilage).

use noumena_base_rules::settlement::{SettlementEngine, economy::CropPlot};
use noumena_mod_sdk::{
    Coord, EntityId,
    schema::settlement::{
        ColonyId, Revision, RuleError,
        economy::{LotLocation, TransferRequest},
    },
};

#[test]
fn s03_real_goods_conservation_recipes_stock_targets_and_spoilage() {
    let mut eng = SettlementEngine::new(42);
    let col = ColonyId(1);
    let store = eng.economy.add_container(
        col,
        Coord {
            x: 10,
            y: 10,
            z: 16,
        },
        100,
        false,
        Vec::new(),
    );
    let cooler = eng.economy.add_container(
        col,
        Coord {
            x: 11,
            y: 10,
            z: 16,
        },
        100,
        true,
        Vec::new(),
    );
    let out_box = eng.economy.add_container(
        col,
        Coord {
            x: 12,
            y: 10,
            z: 16,
        },
        4,
        false,
        Vec::new(),
    );

    let grain = eng.economy.seed_lot(
        "noumena.base:raw_grain",
        10,
        LotLocation::Container(EntityId::new(store).expect("non-zero entity id")),
    );
    let beans = eng.economy.seed_lot(
        "noumena.base:raw_beans",
        10,
        LotLocation::Container(EntityId::new(store).expect("non-zero entity id")),
    );
    let warm_grain = eng.economy.seed_lot(
        "noumena.base:raw_grain",
        4,
        LotLocation::Container(EntityId::new(store).expect("non-zero entity id")),
    );
    let cool_grain = eng.economy.seed_lot(
        "noumena.base:raw_grain",
        4,
        LotLocation::Container(EntityId::new(cooler).expect("non-zero entity id")),
    );

    // Single-use reservation token replay returns ExpiredReservation with zero mutation.
    let plan = eng
        .economy
        .reserve_transfer(&TransferRequest {
            actor: EntityId::new(1).expect("non-zero entity id"),
            colony: col,
            source_lot: EntityId::new(grain).expect("non-zero entity id"),
            destination: LotLocation::Carried(EntityId::new(1).expect("non-zero entity id")),
            quantity: 3,
            expected_lot_rev: Revision(1),
            expected_dest_rev: None,
        })
        .unwrap();
    let rcpt = eng.economy.commit_transfer(&plan, 1).unwrap();
    assert_eq!(rcpt.quantity, 3);
    assert_eq!(
        eng.economy.commit_transfer(&plan, 2),
        Err(RuleError::ExpiredReservation)
    );
    assert_eq!(eng.economy.total_stock("noumena.base:raw_grain"), 18);

    // Cook meals in stock-target mode (target = 2); stops at 2, conserves inputs & outputs.
    let oid = eng
        .economy
        .queue_recipe(100, out_box, "noumena.base:cooked_meal", 2, true, &[])
        .unwrap();
    for _ in 0..3 {
        let _ = eng.economy.step_recipe_order(oid, 120, true, 10);
    }
    assert_eq!(eng.economy.total_stock("noumena.base:cooked_meal"), 2);
    assert_eq!(eng.economy.total_stock("noumena.base:raw_beans"), 8);
    let _ = beans;

    // Repeated crop harvest without regrowth yields 0.
    eng.economy.crops.insert(
        [5, 5, 16],
        CropPlot {
            coord: [5, 5, 16],
            crop_def: "noumena.base:raw_grain".into(),
            growth_permille: 1000,
            yield_qty: 5,
        },
    );
    assert_eq!(eng.economy.harvest_crop([5, 5, 16]), 5);
    assert_eq!(eng.economy.harvest_crop([5, 5, 16]), 0);

    // Cooling halves freshness decay; warm spoils to waste once while cooled survives!
    eng.economy.step_freshness(3 * 72_000);
    assert_eq!(
        eng.economy.lots[&warm_grain].definition,
        "noumena.base:waste"
    );
    assert_eq!(
        eng.economy.lots[&cool_grain].definition,
        "noumena.base:raw_grain"
    );
    assert!(eng.economy.lots[&cool_grain].freshness > 400);

    // Destroying container drops contents safely to ground with zero lost goods.
    let before_total: u32 = eng.economy.lots.values().map(|l| l.quantity).sum();
    assert!(eng.economy.destroy_container(out_box).is_some());
    let after_total: u32 = eng.economy.lots.values().map(|l| l.quantity).sum();
    assert_eq!(before_total, after_total);
}
