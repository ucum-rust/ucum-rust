//! The generator's guarantees (spec/10).

use std::collections::BTreeSet;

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
fn conversions_do_not_offer_underflow_as_zero() {
    // spec/10 rule 6: a zero result must convert back to the value.
    let ucum = Ucum::new().unwrap();
    let mut fake = Generator::seeded(1)
        .unwrap()
        .with_config(Config::default().with_special_probability(1.0));
    for _ in 0..3000 {
        let c = fake.conversion();
        if c.result.is_normal() {
            continue;
        }
        let back = ucum.convert(c.result, &c.to, &c.from);
        assert!(
            back.as_ref()
                .is_ok_and(|back| (back - c.value).abs() <= 1e-9 * c.value),
            "{} {} = {} {}, back: {back:?}",
            c.value,
            c.from,
            c.result,
            c.to
        );
    }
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

#[test]
fn exponents_stay_within_the_maximum() {
    // spec/10 rule 9
    for (max, expected) in [
        (1, vec![-1]),
        (2, vec![-2, -1, 2]),
        (3, vec![-3, -2, -1, 2, 3]),
    ] {
        let config = Config::default()
            .with_max_components(1)
            .with_max_depth(0)
            .with_annotation_probability(0.0)
            .with_factor_probability(0.0)
            .with_exponent_probability(1.0)
            .with_max_exponent(max);
        let mut fake = Generator::seeded(13).unwrap().with_config(config);
        let mut seen: Vec<i32> = fake
            .expressions()
            .take(1000)
            .map(|e| {
                // No UCUM code ends in a digit outside brackets.
                let unit = e.trim_end_matches(|c: char| c.is_ascii_digit() || c == '-');
                e.strip_prefix(unit).unwrap().parse().unwrap()
            })
            .collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, expected, "max {max}");
    }
}

#[test]
fn atom_and_prefix_honor_the_config() {
    // spec/10 rule 9
    let atoms = |config: Config| -> Vec<&'static ucum_core::Atom> {
        let mut fake = Generator::seeded(14).unwrap().with_config(config);
        (0..2000).map(|_| fake.atom()).collect()
    };
    let any = atoms(Config::default());
    assert!(any.iter().any(|a| a.is_arbitrary) && any.iter().any(|a| a.is_special));
    let proper = atoms(Config::default().with_arbitrary(false));
    assert!(proper.iter().all(|a| !a.is_arbitrary));
    assert!(proper.iter().any(|a| a.code == "[car_m]"));
    let common = atoms(Config::default().with_common(true));
    assert!(common.iter().any(|a| a.code == "[iU]"));
    assert!(common.iter().any(|a| a.code == "m[Hg]"));
    assert!(common.iter().all(|a| a.code != "[car_m]"));
    let both = atoms(Config::default().with_common(true).with_arbitrary(false));
    assert!(both.iter().all(|a| !a.is_arbitrary && a.code != "[car_m]"));

    let prefixes = |config: Config| -> BTreeSet<&'static str> {
        let mut fake = Generator::seeded(15).unwrap().with_config(config);
        (0..2000)
            .map(|_| fake.prefix().unwrap().code.as_str())
            .collect()
    };
    assert_eq!(prefixes(Config::default()).len(), 24);
    assert_eq!(prefixes(Config::default().with_common(true)).len(), 9);
}

#[test]
fn common_applies_to_units_special_units_and_pairs() {
    // spec/10 rule 9
    type Draw = fn(&mut Generator<'static>) -> Vec<String>;
    let draws: [(&str, f64, Draw); 4] = [
        ("unit", 0.0, |fake| vec![fake.unit()]),
        ("special unit", 1.0, |fake| vec![fake.expression()]),
        ("pair", 0.0, |fake| {
            let (a, b) = fake.commensurable_pair();
            vec![a, b]
        }),
        ("special pair", 1.0, |fake| {
            let (a, b) = fake.commensurable_pair();
            vec![a, b]
        }),
    ];
    let config = Config::default().with_prefix_probability(0.0);
    let mut atoms = Generator::seeded(16)
        .unwrap()
        .with_config(config.clone().with_common(true));
    let everyday: BTreeSet<&str> = (0..5000).map(|_| atoms.atom().code.as_str()).collect();
    for (name, special, draw) in draws {
        for common in [false, true] {
            let config = config
                .clone()
                .with_common(common)
                .with_special_probability(special);
            let mut fake = Generator::seeded(17).unwrap().with_config(config);
            let rare = (0..1000)
                .flat_map(|_| draw(&mut fake))
                .find(|code| !everyday.contains(code.as_str()));
            assert_eq!(rare.is_none(), common, "{name}, common {common}: {rare:?}");
        }
    }
}

type IsKind<'a> = &'a dyn Fn(&str) -> bool;

#[test]
fn every_kind_of_invalid_expression_appears() {
    // spec/10 rule 7
    let ucum = ucum_core::ucum().unwrap();
    let mut fake = Generator::seeded(16).unwrap();
    let all: Vec<String> = (0..3000).map(|_| fake.invalid_expression()).collect();
    let known = |e: &str| ucum.validate(e).is_ok();
    let kinds: [(&str, IsKind); 9] = [
        ("dangling operator", &|e| {
            e.strip_suffix('.').is_some_and(known)
        }),
        ("doubled operator", &|e| e.contains("../")),
        ("unclosed parenthesis", &|e| {
            e.starts_with('(') && !e.contains(')')
        }),
        ("unopened parenthesis", &|e| {
            e.strip_suffix(')').is_some_and(known)
        }),
        ("unknown atom", &|e| {
            e.strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .is_some_and(|name| name.len() == 6 && name.bytes().all(|b| b.is_ascii_lowercase()))
        }),
        ("prefix on a non-metric atom", &|e| {
            ucum.prefixes().iter().any(|p| {
                e.strip_prefix(p.code.as_str())
                    .and_then(|rest| ucum.atom(rest))
                    .is_some_and(|a| !a.is_metric)
            })
        }),
        ("digits glued to a unit", &|e| {
            let unit = e.trim_start_matches(|c: char| c.is_ascii_digit());
            unit != e && known(unit)
        }),
        ("space", &|e| {
            e.split_once(' ').is_some_and(|(a, b)| known(a) && known(b))
        }),
        ("unclosed annotation", &|e| {
            e.contains('{') && !e.contains('}')
        }),
    ];
    for (name, is_kind) in kinds {
        let count = all.iter().filter(|e| is_kind(e)).count();
        // Each is one in nine draws.
        assert!(count > 200, "{name}: {count} of {}", all.len());
    }
}

#[test]
fn values_vary_over_their_range() {
    let mut fake = Generator::seeded(17).unwrap();
    let values: Vec<f64> = (0..5000).map(|_| fake.value()).collect();
    for v in &values {
        assert!((1e-6..=9999.0).contains(v), "{v}");
        let digits = ucum_core::format_number(*v)
            .replace('.', "")
            .trim_matches('0')
            .len();
        assert!((1..=4).contains(&digits), "{v}");
    }
    assert!(values.iter().any(|v| *v < 1e-2));
    assert!(values.iter().any(|v| *v > 1e3));
    assert!(values.iter().any(|v| v.fract() == 0.0));
}

#[test]
fn drawing_from_the_random_source_advances_the_generator() {
    let mut a = Generator::seeded(18).unwrap();
    let mut b = Generator::seeded(18).unwrap();
    let drawn = a.rng_mut().next_u64();
    assert_eq!(drawn, Rng::new(18).next_u64());
    let ours: Vec<String> = a.expressions().take(20).collect();
    let theirs: Vec<String> = b.expressions().take(20).collect();
    assert_ne!(ours, theirs);
}

#[test]
fn conversions_display_as_equations() {
    let mut fake = Generator::seeded(3).unwrap();
    let mut c = fake.conversion();
    c.value = 2.0;
    c.from = "[ft_i]".into();
    c.result = 24.0;
    c.to = "[in_i]".into();
    assert_eq!(c.to_string(), "2 [ft_i] = 24 [in_i]");
}

#[test]
fn table_errors_are_reported() {
    let cause = ucum_core::ucum().unwrap().validate("nope").unwrap_err();
    let error = FakeError::from(cause.clone());
    assert_eq!(
        error.to_string(),
        format!("cannot load the UCUM table: {cause}")
    );
    let source = std::error::Error::source(&error).unwrap();
    assert_eq!(source.to_string(), cause.to_string());
}

#[test]
fn a_table_of_one_unit_still_generates() {
    // spec/10 rules 6 and 8: nothing fails, though no two units differ.
    let one = Ucum::from_xml(r#"<root><base-unit Code="x" CODE="X" dim="L"/></root>"#).unwrap();
    for config in [Config::default(), Config::default().with_common(true)] {
        let mut fake = Generator::new(&one, Rng::new(1))
            .unwrap()
            .with_config(config);
        assert!(fake.prefix().is_none());
        assert_eq!(fake.atom().code, "x");
        assert_eq!(fake.commensurable_pair(), ("x".into(), "x".into()));
        let c = fake.conversion();
        assert_eq!((c.from.as_str(), c.to.as_str()), ("x", "x"));
        for _ in 0..200 {
            assert!(one.canonical(&fake.expression()).is_ok());
            assert!(one.validate(&fake.invalid_expression()).is_err());
        }
    }
    // With a prefix, a unit pairs with its canonical form.
    let two = Ucum::from_xml(
        r#"<root><prefix Code="k" CODE="K"><name>kilo</name><value value="1e3"/></prefix><base-unit Code="x" CODE="X" dim="L"/></root>"#,
    )
    .unwrap();
    let mut fake = Generator::new(&two, Rng::new(2)).unwrap();
    assert_eq!(fake.commensurable_pair(), ("kx".into(), "x".into()));
}

#[test]
fn a_unit_the_library_always_rejects_falls_back() {
    // spec/10 rule 3: `k` on `x` spells the special unit `kx`, which has no
    // canonical form, so every prefixed candidate is rejected.
    let table = Ucum::from_xml(
        r#"<root><prefix Code="k" CODE="K"><name>kilo</name><value value="1e3"/></prefix><base-unit Code="x" CODE="X" dim="L"/><unit Code="kx" CODE="KX" isMetric="no" isSpecial="yes"><name>s</name><property>p</property><value Unit="x" UNIT="X"><function name="Cel" value="1" Unit="x"/></value></unit></root>"#,
    )
    .unwrap();
    let config = Config::default()
        .with_max_components(1)
        .with_max_depth(0)
        .with_prefix_probability(1.0)
        .with_annotation_probability(0.0)
        .with_factor_probability(0.0)
        .with_exponent_probability(0.0);
    let mut fake = Generator::new(&table, Rng::new(1))
        .unwrap()
        .with_config(config);
    assert_eq!(fake.unit(), "x");
    assert_eq!(fake.expression(), "x");
}

#[test]
fn special_probability_controls_both_pairs_and_conversions() {
    let table = ucum_core::ucum().unwrap();
    for common in [false, true] {
        for special in [false, true] {
            let config = Config::default()
                .with_common(common)
                .with_special_probability(if special { 1.0 } else { 0.0 });
            let mut g = Generator::seeded(1).unwrap().with_config(config);
            for _ in 0..500 {
                let c = g.conversion();
                for (a, b) in [g.commensurable_pair(), (c.from, c.to)] {
                    assert_ne!(a, b);
                    assert_eq!(
                        [&a, &b]
                            .iter()
                            .any(|s| table.atom(s).is_some_and(|a| a.is_special)),
                        special,
                        "{a} {b}"
                    );
                }
            }
        }
    }
}

#[test]
fn powers_of_ten_respect_the_exponent_bound() {
    for probability in [0.05, 1.0] {
        let config = Config::default()
            .with_max_components(1)
            .with_max_depth(0)
            .with_max_exponent(1)
            .with_factor_probability(probability);
        let mut g = Generator::seeded(1).unwrap().with_config(config);
        let mut seen = false;
        for e in g.expressions().take(1000) {
            if let Some(n) = e.trim_start_matches('/').strip_prefix("10*") {
                seen = true;
                assert!(n.parse::<i32>().unwrap().unsigned_abs() <= 1, "{e}");
            }
        }
        assert!(seen);
    }
}

#[test]
fn rejected_conversions_still_produce_a_valid_pair() {
    // A custom temperature reference with an extreme scale still produces a
    // valid conversion, while a pair whose conversions fail in both directions
    // falls back to grouping the base unit (spec/10 rule 8).
    let table = Ucum::from_xml(
        r#"<root>
        <base-unit Code="x" CODE="X" dim="L"/>
        <unit Code="y" CODE="Y" isSpecial="yes">
          <value Unit="x"><function name="Cel" Unit="100.x" value="1e308"/></value>
        </unit>
    </root>"#,
    )
    .unwrap();
    let mut g = Generator::new(&table, Rng::new(1))
        .unwrap()
        .with_config(Config::default().with_special_probability(1.0));
    let c = g.conversion();
    assert_ne!(c.from, c.to);
    assert_eq!(table.convert(c.value, &c.from, &c.to).unwrap(), c.result);

    let unconvertible = Ucum::from_xml(
        r#"<root>
        <base-unit Code="x" CODE="X" dim="L"/>
        <unit Code="l" CODE="L" isSpecial="yes">
          <value Unit="100.x2"><function name="ln" Unit="100.x2" value="1e308"/></value>
        </unit>
        <unit Code="t" CODE="T" isSpecial="yes">
          <value Unit="x2"><function name="tanTimes100" Unit="x2" value="1"/></value>
        </unit>
    </root>"#,
    )
    .unwrap();
    let mut g = Generator::new(&unconvertible, Rng::new(1))
        .unwrap()
        .with_config(Config::default().with_special_probability(1.0));
    let c = g.conversion();
    assert_eq!(
        (c.from.as_str(), c.to.as_str(), c.result),
        ("x", "(x)", 1.0)
    );

    // Requesting special units on a table without any falls back cleanly, and
    // toggling `common` off restores the full non-metric pool.
    let no_special =
        Ucum::from_xml(r#"<root><base-unit Code="x" CODE="X" dim="L"/></root>"#).unwrap();
    let mut g = Generator::new(&no_special, Rng::new(1))
        .unwrap()
        .with_config(Config::default().with_common(true))
        .with_config(Config::default().with_special_probability(1.0));
    assert!(no_special.canonical(&g.expression()).is_ok());
}
