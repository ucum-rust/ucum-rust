//! The generator's guarantees (spec/10).

use ucum_core::Ucum;
use ucum_fake::{Config, FakeError, Generator, Rng};

const SEEDS: std::ops::Range<u64> = 0..20;

#[test]
fn the_same_seed_gives_the_same_data() {
    // spec/10 rule 2
    let mut a = Generator::seeded(42).unwrap();
    let mut b = Generator::seeded(42).unwrap();
    for _ in 0..200 {
        assert_eq!(a.expression(), b.expression());
        assert_eq!(a.quantity(), b.quantity());
        assert_eq!(a.conversion(), b.conversion());
        assert_eq!(a.invalid_expression(), b.invalid_expression());
    }
    let mut c = Generator::seeded(43).unwrap();
    let mut a = Generator::seeded(42).unwrap();
    let ours: Vec<String> = a.expressions().take(20).collect();
    let theirs: Vec<String> = c.expressions().take(20).collect();
    assert_ne!(ours, theirs);
}

#[test]
fn expressions_and_units_canonicalize() {
    // spec/10 rules 3 and 4
    let ucum = ucum_core::ucum().unwrap();
    for seed in SEEDS {
        let mut fake = Generator::seeded(seed).unwrap();
        for _ in 0..500 {
            let e = fake.expression();
            assert!(ucum.canonical(&e).is_ok(), "seed {seed}: {e}");
            let u = fake.unit();
            assert!(ucum.canonical(&u).is_ok(), "seed {seed}: {u}");
        }
    }
}

#[test]
fn expressions_cover_the_grammar() {
    let mut fake = Generator::seeded(1).unwrap().with_config(
        Config::default()
            .with_max_depth(2)
            .with_annotation_probability(0.5),
    );
    let all: Vec<String> = fake.expressions().take(2000).collect();
    for needle in [".", "/", "(", "{", "10*"] {
        assert!(
            all.iter().any(|e| e.contains(needle)),
            "no {needle:?} in 2000 expressions"
        );
    }
    assert!(all.iter().any(|e| e.starts_with('/')));
    assert!(all.iter().any(|e| e.chars().any(|c| c.is_ascii_digit())));
}

#[test]
fn special_units_stand_alone() {
    // spec/10 rule 5
    let ucum = ucum_core::ucum().unwrap();
    let mut fake = Generator::seeded(5)
        .unwrap()
        .with_config(Config::default().with_special_probability(1.0));
    for _ in 0..300 {
        let e = fake.expression();
        assert!(ucum.validate(&e).is_ok(), "{e}");
        // A lone special atom, possibly prefixed: never combined with others.
        let alone = ucum.atoms().iter().any(|atom| {
            atom.is_special
                && (e == atom.code
                    || ucum
                        .prefixes()
                        .iter()
                        .any(|p| e == format!("{}{}", p.code, atom.code)))
        });
        assert!(alone, "{e}");
    }
}

#[test]
fn pairs_and_conversions_are_commensurable() {
    // spec/10 rule 6
    let ucum = ucum_core::ucum().unwrap();
    for special in [0.0, 0.5] {
        let mut fake = Generator::seeded(6)
            .unwrap()
            .with_config(Config::default().with_special_probability(special));
        for _ in 0..500 {
            let (a, b) = fake.commensurable_pair();
            assert_ne!(a, b);
            assert!(ucum.is_commensurable(&a, &b).unwrap(), "{a} {b}");
            let c = fake.conversion();
            let expected = ucum.convert(c.value, &c.from, &c.to).unwrap();
            assert!((c.result - expected).abs() <= expected.abs() * 1e-12, "{c}");
            assert!(c.value > 0.0 && c.result.is_finite());
        }
    }
    let mut special = Generator::seeded(7)
        .unwrap()
        .with_config(Config::default().with_special_probability(1.0));
    let any_special = (0..200).any(|_| {
        let (a, b) = special.commensurable_pair();
        [a, b]
            .iter()
            .any(|code| ucum.atom(code).is_some_and(|atom| atom.is_special))
    });
    assert!(any_special);
}

#[test]
fn invalid_expressions_are_rejected() {
    // spec/10 rule 7
    let ucum = ucum_core::ucum().unwrap();
    for seed in SEEDS {
        let mut fake = Generator::seeded(seed).unwrap();
        for _ in 0..200 {
            let e = fake.invalid_expression();
            assert!(ucum.validate(&e).is_err(), "seed {seed}: {e}");
        }
    }
}

#[test]
fn quantities_parse_and_values_are_plausible() {
    let ucum = ucum_core::ucum().unwrap();
    let mut fake = Generator::seeded(8).unwrap();
    for _ in 0..500 {
        let q = fake.quantity();
        assert!(q.value > 0.0 && q.value < 1e7, "{q}");
        let parsed = ucum.parse_quantity(&q.to_string()).unwrap();
        assert_eq!(parsed.unit, q.unit);
    }
}

#[test]
fn atoms_and_prefixes_come_from_the_table() {
    let ucum = ucum_core::ucum().unwrap();
    let mut fake = Generator::seeded(9).unwrap();
    for _ in 0..300 {
        assert!(ucum.atom(&fake.atom().code).is_some());
        assert!(ucum.prefix(&fake.prefix().unwrap().code).is_some());
    }
}

#[test]
fn config_switches_are_honored() {
    let config = Config::default()
        .with_arbitrary(false)
        .with_annotation_probability(0.0)
        .with_factor_probability(0.0)
        .with_group_probability(0.0)
        .with_prefix_probability(0.0)
        .with_exponent_probability(0.0)
        .with_max_components(1);
    let ucum = ucum_core::ucum().unwrap();
    let mut fake = Generator::seeded(10).unwrap().with_config(config.clone());
    assert_eq!(fake.config(), &config);
    for _ in 0..500 {
        let e = fake.expression();
        let leading = e.strip_prefix('/').unwrap_or(&e);
        let atom = ucum
            .atom(leading)
            .unwrap_or_else(|| panic!("{e} is not a bare atom"));
        assert!(!atom.is_arbitrary && !atom.is_special, "{e}");
    }
    // A prefix only ever lands on a metric atom (spec/03 rule 3).
    let mut prefixed = Generator::seeded(11)
        .unwrap()
        .with_config(Config::default().with_prefix_probability(1.0));
    for _ in 0..500 {
        let u = prefixed.unit();
        if ucum.atom(&u).is_none() {
            assert!(ucum.validate(&u).is_ok(), "{u}");
        }
    }
}

#[test]
fn custom_tables_and_empty_tables() {
    let tiny = Ucum::from_xml(
        r#"<root><prefix Code="k" CODE="K"><name>kilo</name><value value="1e3"/></prefix><base-unit Code="m" CODE="M" dim="L"/><unit Code="ft" CODE="FT" isMetric="no"><name>foot</name><property>length</property><value Unit="m" UNIT="M" value="0.3048">0.3048</value></unit></root>"#,
    )
    .unwrap();
    let mut fake = Generator::new(&tiny, Rng::new(1)).unwrap();
    assert!(std::ptr::eq(fake.ucum(), &tiny));
    for _ in 0..100 {
        assert!(tiny.canonical(&fake.expression()).is_ok());
        let (a, b) = fake.commensurable_pair();
        assert!(tiny.is_commensurable(&a, &b).unwrap(), "{a} {b}");
        assert!(tiny.validate(&fake.invalid_expression()).is_err());
    }
    let _ = fake.rng_mut().next_u64();

    let empty = Ucum::from_xml("<root/>").unwrap();
    let error = Generator::new(&empty, Rng::new(1)).unwrap_err();
    assert_eq!(error, FakeError::EmptyTable);
    assert!(error.to_string().contains("no proper units"));
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn common_mode_uses_everyday_units() {
    let ucum = ucum_core::ucum().unwrap();
    let config = Config::default()
        .with_common(true)
        .with_special_probability(0.2);
    let mut fake = Generator::seeded(12).unwrap().with_config(config);
    let everyday = [
        "m", "g", "s", "L", "l", "mol", "h", "min", "d", "%", "[in_i]", "[lb_av]",
    ];
    let mut hits = 0;
    for _ in 0..500 {
        let e = fake.expression();
        assert!(ucum.validate(&e).is_ok(), "{e}");
        if everyday.iter().any(|u| e.contains(u)) {
            hits += 1;
        }
        let (a, b) = fake.commensurable_pair();
        assert!(ucum.is_commensurable(&a, &b).unwrap(), "{a} {b}");
    }
    assert!(hits > 250, "{hits}");
}

#[test]
fn unseeded_generators_work() {
    let ucum = ucum_core::ucum().unwrap();
    let mut fake = Generator::from_entropy().unwrap();
    assert!(ucum.canonical(&fake.expression()).is_ok());
}

#[test]
fn extreme_shapes_finish() {
    // spec/10 rule 8
    let ucum = ucum_core::ucum().unwrap();
    let config = Config::default()
        .with_max_components(usize::MAX)
        .with_max_depth(usize::MAX)
        .with_group_probability(1.0);
    let mut fake = Generator::seeded(1).unwrap().with_config(config);
    for _ in 0..5 {
        let e = fake.expression();
        assert!(ucum.canonical(&e).is_ok(), "{e}");
    }
}
