use noumena_world::noise::{fbm2, lattice, value2, value3};

#[test]
fn noise_is_pure() {
    assert_eq!(
        lattice(7, -3, 9, 2).to_bits(),
        lattice(7, -3, 9, 2).to_bits()
    );
    assert_ne!(lattice(7, -3, 9, 2), lattice(8, -3, 9, 2));
    assert_eq!(
        value2(7, 1.25, -8.5).to_bits(),
        value2(7, 1.25, -8.5).to_bits()
    );
    assert_eq!(
        value3(7, 1.25, -8.5, 3.75).to_bits(),
        value3(7, 1.25, -8.5, 3.75).to_bits()
    );
    assert_eq!(
        fbm2(7, 10.1, 20.2, 5).to_bits(),
        fbm2(7, 10.1, 20.2, 5).to_bits()
    );
    assert_eq!(
        value2(7, 3.0, 4.0),
        lattice(7, 3, 4, 0),
        "value noise passes through the lattice"
    );
}

#[test]
fn noise_in_range() {
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for i in -60..60 {
        for j in -60..60 {
            let (x, y) = (f64::from(i) * 0.37, f64::from(j) * 0.41);
            let samples = [
                lattice(1, i64::from(i), i64::from(j), 5),
                value2(1, x, y),
                value3(1, x, y, x - y),
                fbm2(1, x, y, 6),
            ];
            for v in samples {
                assert!((-1.0..=1.0).contains(&v), "{v} out of range at ({x}, {y})");
                low = low.min(v);
                high = high.max(v);
            }
        }
    }
    assert!(
        low < -0.5 && high > 0.5,
        "noise should span its range, got {low}..{high}"
    );
}
