//! API behavior beyond the functional suite: special and arbitrary units,
//! error variants, case-insensitive codes, quantities, determinism.

use std::cmp::Ordering;

use ucum_core::{
    Case, Error, EssenceError, ParseError, Quantity, SpecialUnitMisuse, Ucum, format_number, ucum,
};

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0)
}

fn convert(value: f64, from: &str, to: &str) -> f64 {
    ucum().unwrap().convert(value, from, to).unwrap()
}

fn parse_error(expression: &str) -> ParseError {
    match ucum().unwrap().validate(expression) {
        Err(Error::Parse { error, .. }) => error,
        other => panic!("{expression:?}: expected a parse error, got {other:?}"),
    }
}

fn special_misuse(result: Result<impl std::fmt::Debug, Error>) -> SpecialUnitMisuse {
    match result {
        Err(Error::SpecialUnit { misuse, .. }) => misuse,
        other => panic!("expected a special-unit error, got {other:?}"),
    }
}

#[test]
fn decimal_conversions_are_exact() {
    assert_eq!(convert(1.0, "[in_i]", "cm"), 2.54);
    assert_eq!(convert(1.0, "[ft_i]", "[in_i]"), 12.0);
    assert_eq!(convert(1.0, "[mi_i]", "m"), 1609.344);
    assert_eq!(convert(6.3, "mm", "m"), 0.0063);
    assert_eq!(convert(1.0, "L", "mL"), 1000.0);
    assert_eq!(convert(1.0, "l", "L"), 1.0);
    assert_eq!(convert(1.0, "cm3", "mL"), 1.0);
    assert_eq!(convert(1.0, "h", "s"), 3600.0);
    assert_eq!(convert(1.0, "%", "1"), 0.01);
    assert_eq!(convert(1.0, "KiBy", "By"), 1024.0);
    assert_eq!(convert(1.0, "10*3", "1"), 1000.0);
    assert_eq!(convert(1.0, "10^3", "10*3"), 1.0);
    assert!(close(convert(1.0, "[lb_av]", "kg"), 0.45359237));
    assert!(close(convert(36.0, "km/h", "m/s"), 10.0));
}

#[test]
fn temperatures() {
    assert!(close(convert(100.0, "Cel", "K"), 373.15));
    assert!(close(convert(37.0, "Cel", "[degF]"), 98.6));
    assert!(close(convert(32.0, "[degF]", "Cel"), 0.0));
    assert!(close(convert(0.0, "[degRe]", "Cel"), 0.0));
    assert!(close(convert(80.0, "[degRe]", "Cel"), 100.0));
    assert!(close(convert(273.15, "K", "Cel"), 0.0));
    assert!(close(convert(0.0, "Cel", "[degF]"), 32.0));
    // Prefixes and numbers scale the measured value (UCUM §22).
    assert!(close(convert(1.0, "kCel", "K"), 1273.15));
    assert!(close(convert(1000.0, "mCel", "Cel"), 1.0));
    assert!(close(convert(1.0, "2.Cel", "K"), 275.15));
}

#[test]
fn temperatures_preserve_freezing_and_nearby_differences() {
    // spec/05 rule 2 and spec/04 rules 9 and 11
    let u = ucum().unwrap();
    let freezing = [
        (0.0, "Cel"),
        (32.0, "[degF]"),
        (0.0, "[degRe]"),
        (16.0, "2.[degF]"),
        (273.15, "K"),
    ];
    for (x, from) in freezing {
        for (y, to) in freezing {
            assert_eq!(u.convert(x, from, to).unwrap(), y, "{from} -> {to}");
            assert_eq!(u.converter(from, to).unwrap().convert(x).unwrap(), y);
            assert_eq!(
                u.compare(&Quantity::new(x, from), &Quantity::new(y, to))
                    .unwrap(),
                Some(Ordering::Equal)
            );
        }
    }
    for (zero, unit) in [(-273.15, "Cel"), (-459.67, "[degF]"), (-218.52, "[degRe]")] {
        assert_eq!(u.convert(0.0, "K", unit).unwrap(), zero);
        assert_eq!(u.convert(zero, unit, "K").unwrap(), 0.0);
    }
    for x in [273.15_f64.next_down(), 273.15_f64.next_up()] {
        let delta = x - 273.15;
        assert_eq!(u.convert(x, "K", "[degRe]").unwrap(), delta * 0.8);
    }
    for x in [32.0_f64.next_down(), 32.0_f64.next_up()] {
        let delta = x - 32.0;
        assert_eq!(u.convert(x, "[degF]", "Cel").unwrap(), delta * (5.0 / 9.0));
        assert_eq!(
            u.convert(x, "[degF]", "[degRe]").unwrap(),
            delta * (4.0 / 9.0)
        );
        assert_eq!(
            u.compare(&Quantity::new(x, "[degF]"), &Quantity::new(0.0, "Cel"))
                .unwrap(),
            delta.partial_cmp(&0.0)
        );
    }
}

#[test]
fn temperature_conversions_stay_ordered_across_the_midpoint() {
    // spec/05 rule 2. The two formulas must meet without a downward step.
    let u = ucum().unwrap();
    let scales = [
        ("[degF]", -459.67, -213.835_f64),
        ("K", 0.0, 136.575),
        ("Cel", -273.15, -136.575),
        ("[degRe]", -218.52, -109.26),
        ("2.[degF]", -229.835, -106.9175),
    ];
    for (from, zero, mid) in scales {
        for (to, target_zero, target_mid) in scales {
            let converter = u.converter(from, to).unwrap();
            for (x, y) in [(mid, target_mid), (zero, target_zero)] {
                let [below, at, above] = [x.next_down(), x, x.next_up()].map(|value| {
                    let direct = u.convert(value, from, to).unwrap();
                    assert_eq!(converter.convert(value).unwrap(), direct);
                    direct
                });
                assert!(
                    below <= at && at <= above,
                    "{from} -> {to}: {below}, {at}, {above}"
                );
                assert_eq!(at, y, "{x} {from} -> {to}");
                assert_eq!(
                    u.compare(&Quantity::new(x, from), &Quantity::new(y, to))
                        .unwrap(),
                    Some(Ordering::Equal)
                );
            }
        }
    }
}

#[test]
fn scaled_temperatures_do_not_reverse_at_the_midpoint() {
    // spec/05 rule 2. Combining the two factors can change the last bit,
    // for example when converting [degRe] to 9.Cel.
    let u = ucum().unwrap();
    for (from, mid, to) in [
        ("[degRe]", -109.26_f64, "Cel"),
        ("Cel", -136.575, "[degRe]"),
    ] {
        for a in 1..=30 {
            let x = mid / f64::from(a);
            let values = [
                x.next_down().next_down(),
                x.next_down(),
                x,
                x.next_up(),
                x.next_up().next_up(),
            ];
            let source = format!("{a}.{from}");
            for b in 1..=30 {
                let target = format!("{b}.{to}");
                let converter = u.converter(&source, &target).unwrap();
                let results = values.map(|v| converter.convert(v).unwrap());
                assert!(results.is_sorted(), "{source} -> {target}: {results:?}");
            }
        }
    }
}

#[test]
fn temperature_conversions_respect_custom_references() {
    // spec/05 rule 2. These synthetic scales have equal degree sizes.
    let u = tiny(
        r#"<unit Code="c" CODE="C"><value Unit="m"><function name="Cel" value="1" Unit="m"/></value></unit>
        <unit Code="r" CODE="R"><value Unit="m"><function name="degRe" value="1" Unit="m"/></value></unit>"#,
    ).unwrap();
    assert!(close(u.convert(0.0, "c", "r").unwrap(), 54.63));
    assert!(close(u.convert(0.0, "r", "c").unwrap(), -54.63));
}

#[test]
fn logarithmic_and_other_special_units() {
    assert!(close(convert(10.0, "dB", "B"), 1.0));
    assert!(close(convert(1.0, "B", "1"), 10.0));
    assert!(close(convert(1.0, "Np", "1"), std::f64::consts::E));
    assert!(close(convert(20.0, "dB[SPL]", "Pa"), 2e-4));
    assert!(close(convert(2e-5, "Pa", "B[SPL]"), 0.0));
    assert!(close(convert(1.0, "B[W]", "W"), 10.0));
    assert!(close(convert(1.0, "B[kW]", "W"), 10_000.0));
    assert!(close(convert(7.0, "[pH]", "mol/L"), 1e-7));
    assert!(close(convert(1e-7, "mol/L", "[pH]"), 7.0));
    assert!(close(convert(100.0, "%[slope]", "deg"), 45.0));
    assert!(close(
        convert(100.0, "[p'diop]", "rad"),
        std::f64::consts::FRAC_PI_4
    ));
    assert!(close(convert(45.0, "deg", "%[slope]"), 100.0));
    assert!(close(convert(3.0, "bit_s", "1"), 8.0));
    assert!(close(convert(2.0, "[hp'_X]", "1"), 0.01));
    assert!(close(convert(1.0, "[hp'_C]", "1"), 0.01));
    assert!(close(convert(1.0, "[hp'_M]", "1"), 0.001));
    assert!(close(convert(1.0, "[hp'_Q]", "1"), 2e-5));
    assert!(close(convert(2.0, "[m/s2/Hz^(1/2)]", "m2/s4/Hz"), 4.0));
    // Special to special through the shared proper unit.
    assert!(close(convert(0.0, "Cel", "[degRe]"), 0.0));
    // Special scaled by dimensionless factor or annotation.
    assert!(close(convert(2.0, "Cel/2", "K"), 274.15));
    assert!(close(convert(1.0, "Cel.{air}", "K"), 274.15));
    // Special to scaled proper unit uses exact decimal inversion.
    assert_eq!(convert(-7.0, "B", "10*-9"), 100.0);
}

#[test]
fn special_unit_misuse_is_a_typed_error() {
    let ucum = ucum().unwrap();
    // Syntactically valid...
    for expression in ["Cel2", "/Cel", "Cel.[degF]", "Cel/s", "s/Cel"] {
        assert!(ucum.validate(expression).is_ok(), "{expression}");
    }
    // ...but not meaningful.
    assert_eq!(
        special_misuse(ucum.canonical("Cel2")),
        SpecialUnitMisuse::Exponent
    );
    assert_eq!(
        special_misuse(ucum.canonical("/Cel")),
        SpecialUnitMisuse::Inverted
    );
    assert_eq!(
        special_misuse(ucum.canonical("s/Cel")),
        SpecialUnitMisuse::Inverted
    );
    assert_eq!(
        special_misuse(ucum.canonical("Cel.[degF]")),
        SpecialUnitMisuse::Multiple
    );
    assert_eq!(
        special_misuse(ucum.convert(1.0, "Cel/s", "K/s")),
        SpecialUnitMisuse::WithDimensionedUnit
    );
    assert_eq!(
        special_misuse(ucum.convert(1.0, "m.Cel", "K")),
        SpecialUnitMisuse::WithDimensionedUnit
    );
    assert_eq!(
        special_misuse(ucum.canonical("Cel")),
        SpecialUnitMisuse::NoRatioScale
    );
    assert!(ucum.is_commensurable("Cel", "K").unwrap());
    assert!(ucum.is_commensurable("[degF]", "Cel").unwrap());
    assert!(!ucum.is_commensurable("Cel", "m").unwrap());
}

#[test]
fn arbitrary_units() {
    let ucum = ucum().unwrap();
    assert!(ucum.is_commensurable("[IU]", "[iU]").unwrap());
    assert!(!ucum.is_commensurable("[iU]", "[CFU]").unwrap());
    assert!(!ucum.is_commensurable("[iU]", "1").unwrap());
    assert!(close(convert(1.0, "[IU]/L", "[iU]/mL"), 0.001));
    assert!(close(convert(5.0, "k[IU]", "[IU]"), 5000.0));
    assert_eq!(ucum.canonical("[iU]/mL").unwrap().unit(), "[iU].m-3");
    let error = ucum.convert(1.0, "[iU]", "[CFU]").unwrap_err();
    assert!(matches!(error, Error::NotCommensurable { .. }), "{error:?}");
}

#[test]
fn not_commensurable_reports_dimensions() {
    match ucum().unwrap().convert(1.0, "m", "s") {
        Err(Error::NotCommensurable {
            from_dimension,
            to_dimension,
            ..
        }) => {
            assert_eq!(from_dimension, "m");
            assert_eq!(to_dimension, "s");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn leading_solidus_inverts_only_the_next_component() {
    // UCUM §7: "a leading solidus will invert the unit that directly
    // follows it"; evaluation is left to right.
    let ucum = ucum().unwrap();
    assert!(close(convert(1.0, "/s.m", "m/s"), 1.0));
    assert_eq!(ucum.canonical("/s.m").unwrap().unit(), "m.s-1");
    assert_eq!(ucum.canonical("/(s.m)").unwrap().unit(), "m-1.s-1");
    assert_eq!(ucum.canonical("/min").unwrap().unit(), "s-1");
}

#[test]
fn left_to_right_evaluation() {
    let ucum = ucum().unwrap();
    assert_eq!(ucum.canonical("m/s/kg").unwrap().unit(), "g-1.m.s-1");
    assert_eq!(ucum.canonical("m/(s/kg)").unwrap().unit(), "g.m.s-1");
    assert_eq!(ucum.canonical("2.5").unwrap().magnitude(), 10.0); // 2 × 5, not 2.5
}

#[test]
fn canonical_forms() {
    let ucum = ucum().unwrap();
    let newton = ucum.canonical("N").unwrap();
    assert_eq!(newton.unit(), "g.m.s-2");
    assert_eq!(newton.magnitude(), 1000.0);
    assert_eq!(newton.to_string(), "1000 g.m.s-2");
    assert_eq!(
        newton.exponents().collect::<Vec<_>>(),
        vec![("g", 1), ("m", 1), ("s", -2)]
    );
    assert!(!newton.is_dimensionless());
    assert!(ucum.canonical("%").unwrap().is_dimensionless());
    assert!(ucum.canonical("{RBC}").unwrap().is_dimensionless());
    assert_eq!(ucum.canonical("m/m").unwrap().unit(), "1");
    assert_eq!(ucum.canonical("m0").unwrap().unit(), "1");
    assert_eq!(ucum.canonical("cm3").unwrap().magnitude(), 1e-6);
}

#[test]
fn every_atom_has_a_meaning() {
    let ucum = ucum().unwrap();
    for atom in ucum.atoms() {
        if atom.is_special {
            assert!(
                ucum.is_commensurable(&atom.code, &atom.code).unwrap(),
                "{}",
                atom.code
            );
            assert!(
                ucum.convert(1.0, &atom.code, &atom.code).is_ok(),
                "{}",
                atom.code
            );
        } else {
            let canonical = ucum.canonical(&atom.code).unwrap();
            assert!(
                canonical.magnitude().is_finite() && canonical.magnitude() > 0.0,
                "{}: {canonical}",
                atom.code
            );
        }
    }
}

#[test]
fn every_prefix_combines_with_every_metric_atom() {
    let ucum = ucum().unwrap();
    for atom in ucum.atoms().iter().filter(|a| a.is_metric) {
        for prefix in ucum.prefixes() {
            let expression = format!("{}{}", prefix.code, atom.code);
            assert!(ucum.validate(&expression).is_ok(), "{expression}");
        }
    }
    for atom in ucum
        .atoms()
        .iter()
        .filter(|a| !a.is_metric && a.code.starts_with('['))
    {
        let expression = format!("k{}", atom.code);
        assert!(
            matches!(
                parse_error(&expression),
                ParseError::PrefixOnNonMetricUnit { .. }
            ),
            "{expression}"
        );
    }
}

#[test]
fn parse_errors_are_specific() {
    assert_eq!(parse_error(""), ParseError::Empty);
    assert!(matches!(
        parse_error("m/"),
        ParseError::MissingComponent { position: 2 }
    ));
    assert!(matches!(
        parse_error("()"),
        ParseError::MissingComponent { position: 1 }
    ));
    assert!(matches!(
        parse_error("/"),
        ParseError::MissingComponent { position: 1 }
    ));
    assert!(matches!(
        parse_error("mg//dL"),
        ParseError::UnexpectedOperator {
            position: 3,
            operator: '/'
        }
    ));
    assert!(matches!(
        parse_error(".m"),
        ParseError::UnexpectedOperator {
            position: 0,
            operator: '.'
        }
    ));
    assert!(matches!(
        parse_error("(m"),
        ParseError::UnclosedParenthesis { position: 0 }
    ));
    assert!(matches!(
        parse_error("m)"),
        ParseError::UnmatchedParenthesis { position: 1 }
    ));
    assert!(matches!(
        parse_error("[in_i"),
        ParseError::UnclosedBracket { position: 0 }
    ));
    assert!(matches!(
        parse_error("{abc"),
        ParseError::UnclosedAnnotation { position: 0 }
    ));
    assert!(matches!(
        parse_error("{a{b}"),
        ParseError::NestedAnnotation { position: 2 }
    ));
    assert!(matches!(parse_error("-2"), ParseError::SignedNumber { .. }));
    assert!(matches!(
        parse_error("m 2"),
        ParseError::InvalidCharacter {
            position: 1,
            character: ' '
        }
    ));
    assert!(matches!(
        parse_error("m}"),
        ParseError::InvalidCharacter {
            position: 1,
            character: '}'
        }
    ));
    assert!(matches!(
        parse_error("]"),
        ParseError::InvalidCharacter {
            position: 0,
            character: ']'
        }
    ));
    assert!(matches!(
        parse_error("m]"),
        ParseError::InvalidCharacter {
            position: 1,
            character: ']'
        }
    ));
    assert!(matches!(
        parse_error("[in_i]]"),
        ParseError::InvalidCharacter {
            position: 6,
            character: ']'
        }
    ));
    assert!(matches!(
        parse_error("[a[b]"),
        ParseError::InvalidCharacter {
            position: 2,
            character: '['
        }
    ));
    assert!(matches!(
        parse_error("{a} m"),
        ParseError::InvalidCharacter {
            position: 3,
            character: ' '
        }
    ));
    assert!(matches!(parse_error("k"), ParseError::UnknownUnit { .. }));
    assert!(matches!(
        parse_error("[a\u{e9}]"),
        ParseError::InvalidCharacter { position: 2, .. }
    ));
    assert!(matches!(
        parse_error("{a b}"),
        ParseError::InvalidCharacter { position: 2, .. }
    ));
    assert!(matches!(parse_error("foo"), ParseError::UnknownUnit { .. }));
    assert!(matches!(
        parse_error("m{a}{b}"),
        ParseError::MissingOperator { position: 4 }
    ));
    assert!(matches!(
        parse_error("(m)2"),
        ParseError::MissingOperator { position: 3 }
    ));
    assert!(matches!(
        parse_error("m3000000000"),
        ParseError::InvalidExponent { .. }
    ));
    let deep = format!("{}m{}", "(".repeat(100), ")".repeat(100));
    assert!(matches!(parse_error(&deep), ParseError::TooDeep { .. }));
    let ok = format!("{}m{}", "(".repeat(64), ")".repeat(64));
    assert!(ucum().unwrap().validate(&ok).is_ok());
    // Every error renders a message naming the problem.
    for bad in [
        "",
        "m/",
        "mg//dL",
        "(m",
        "m)",
        "[x",
        "{x",
        "{a{b}",
        "-2",
        "m 2",
        "m]",
        "[a[b]",
        "foo",
        "k[in_i]",
        "m{a}{b}",
        "m3000000000",
        &deep,
    ] {
        let message = ucum().unwrap().validate(bad).unwrap_err().to_string();
        assert!(message.starts_with("invalid unit"), "{message}");
    }
}

#[test]
fn exponent_overflow_and_non_finite_results() {
    let ucum = ucum().unwrap();
    assert!(matches!(
        ucum.canonical("m2147483647.m"),
        Err(Error::ExponentOverflow { .. })
    ));
    assert!(matches!(
        ucum.canonical("m-2147483647/m2"),
        Err(Error::ExponentOverflow { .. })
    ));
    assert!(matches!(
        ucum.convert(1.0, "m", "0.m"),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.convert(1.0, "m", "0.s"),
        Err(Error::NotCommensurable { .. })
    ));
    assert!(matches!(
        ucum.convert(1.0, "m", "0.unknown"),
        Err(Error::Parse {
            error: ParseError::UnknownUnit { .. },
            ..
        })
    ));
    assert!(matches!(
        ucum.convert(1.0, "m", "0..m"),
        Err(Error::Parse {
            error: ParseError::UnexpectedOperator { .. },
            ..
        })
    ));
    assert!(matches!(
        ucum.convert(1.0, "m", "m/0"),
        Err(Error::Parse {
            error: ParseError::ZeroFactor { position: 2 },
            ..
        })
    ));
    assert!(matches!(
        ucum.convert(1.0, "m", "0.Cel2"),
        Err(Error::SpecialUnit {
            misuse: SpecialUnitMisuse::Exponent,
            ..
        })
    ));
    assert!(matches!(
        ucum.convert(f64::INFINITY, "[pH]", "mol/L"),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.convert(f64::INFINITY, "[p'diop]", "rad"),
        Err(Error::NonFinite { .. })
    ));
    for angle in [90.0, -90.0, 180.0] {
        assert!(matches!(
            ucum.convert(angle, "deg", "%[slope]"),
            Err(Error::NonFinite { .. })
        ));
    }
    assert!(matches!(
        ucum.convert(-2.0, "[m/s2/Hz^(1/2)]", "m2/s4/Hz"),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.convert(1e308, "1000.[p'diop]", "rad"),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.convert(1e308, "1000.[pH]", "mol/L"),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.convert(-1e308, "1000.B", "1"),
        Err(Error::NonFinite { .. })
    ));
    for zero_target in ["1/(1/0).m", "/(m-1/0)", "0.(m/0)"] {
        assert!(
            matches!(
                ucum.convert(1.0, "m", zero_target),
                Err(Error::Parse {
                    error: ParseError::ZeroFactor { .. },
                    ..
                })
            ),
            "{zero_target}"
        );
    }
    assert!(matches!(
        ucum.convert(1e308, "km", "mm"),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.convert(1.0, "10*2000000000", "10*-2000000000"),
        Err(Error::ExponentOverflow { .. })
    ));
}

#[test]
fn a_converter_gives_the_results_of_convert() {
    // spec/04 rule 11
    let ucum = ucum().unwrap();
    let values = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.1,
        37.0,
        -40.0,
        98.6,
        1e-300,
        1e300,
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let pairs = [
        ("[ft_i]", "m"),
        ("km", "mm"),
        ("10*300.m", "10*290.km"),
        ("[iU]/L", "k[IU]/mL"),
        ("[degF]", "Cel"),
        ("mCel", "K"),
        ("K", "[degRe]"),
        ("mol/L", "[pH]"),
        ("[pH]", "nmol/L"),
        ("dB[SPL]", "Pa"),
        ("B[W]", "dB[kW]"),
        ("deg", "%[slope]"),
        ("[m/s2/Hz^(1/2)]", "m2/s4/Hz"),
    ];
    let (mut converted, mut refused) = (0, 0);
    for (from, to) in pairs {
        let converter = ucum.converter(from, to).unwrap();
        assert_eq!((converter.from_unit(), converter.to_unit()), (from, to));
        for value in values {
            match (converter.convert(value), ucum.convert(value, from, to)) {
                (Ok(a), Ok(b)) => {
                    assert_eq!(a.to_bits(), b.to_bits(), "{value} {from} -> {to}");
                    converted += 1;
                }
                (Err(a), Err(b)) => {
                    assert!(matches!(a, Error::NonFinite { .. }), "{a}");
                    assert_eq!(a.to_string(), b.to_string());
                    refused += 1;
                }
                (a, b) => panic!("{value} {from} -> {to}: {a:?}, {b:?}"),
            }
        }
    }
    assert!(converted > 100 && refused > 40, "{converted} {refused}");
}

#[test]
fn a_converter_reports_unit_problems_when_it_is_made() {
    // spec/04 rule 11
    let ucum = ucum().unwrap();
    for (from, to) in [
        ("m", "s"),
        ("m", "nope"),
        ("nope", "m"),
        ("Cel/s", "K/s"),
        ("[iU]", "[CFU]"),
        ("m", "0.s"),
        ("m", "m/0"),
        ("10*2000000000", "10*-2000000000"),
    ] {
        let made = ucum.converter(from, to).unwrap_err().to_string();
        assert_eq!(made, ucum.convert(1.0, from, to).unwrap_err().to_string());
    }
    let Err(Error::NonFinite { expression }) = ucum.converter("m", "0.m") else {
        panic!("a target of zero scale");
    };
    assert_eq!(expression, "m -> 0.m");
}

#[test]
fn a_converter_outlives_its_registry_and_crosses_threads() {
    // spec/04 rule 11
    let converter = Ucum::new().unwrap().converter("[in_i]", "cm").unwrap();
    let copy = converter.clone();
    let thread = std::thread::spawn(move || copy.convert(1.0).unwrap());
    assert_eq!(thread.join().unwrap(), 2.54);
    assert_eq!(converter.convert(2.0).unwrap(), 5.08);
}

#[test]
fn extreme_exponents_cancel_before_the_final_range_check() {
    let u = ucum().unwrap();
    // Subtracting i32::MIN can succeed even though negating it cannot.
    assert!(
        u.canonical("m-2147483648/m-2147483648")
            .unwrap()
            .is_dimensionless()
    );
    assert_eq!(
        u.canonical("m-1/m-2147483648").unwrap().unit(),
        "m2147483647"
    );
    assert!(matches!(
        u.canonical("/m-2147483648"),
        Err(Error::ExponentOverflow { .. })
    ));

    for unit in ["10*400", "10^-400", "km200", "mm200"] {
        assert!(
            matches!(u.canonical(unit), Err(Error::NonFinite { .. })),
            "{unit}"
        );
        assert_eq!(convert(2.0, unit, unit), 2.0);
        assert_eq!(
            u.canonical(&format!("{unit}/{unit}")).unwrap().magnitude(),
            1.0
        );
        let q = Quantity::new(3.0, unit);
        assert_eq!(u.divide(&q, &q).unwrap(), Quantity::new(1.0, "1"));
    }
    assert_eq!(convert(1.0, "10*401", "10^400"), 10.0);
    assert_eq!(convert(1.0, "10*-400", "10^-401"), 10.0);
    // Non-unit mantissas also normalize rather than overflowing prematurely.
    assert!(close(
        u.canonical("[in_i]150").unwrap().magnitude(),
        0.0254_f64.powi(150)
    ));
    assert!(u.canonical("[mi_i]50").unwrap().magnitude().is_finite());
    assert_eq!(convert(1e308, "[in_i]", "m"), 2.54e306);
    assert_eq!(convert(2.0, "min400", "min400"), 2.0);
    let huge_one = "1".repeat(400);
    assert_eq!(convert(2.0, &huge_one, &huge_one), 2.0);
}

#[test]
fn factors_must_be_positive_but_exponents_may_be_zero() {
    let u = ucum().unwrap();
    for (unit, position) in [("0", 0), ("m/000", 2), ("(00{a}.s)", 1)] {
        assert_eq!(parse_error(unit), ParseError::ZeroFactor { position });
        assert!(
            u.validate(unit)
                .unwrap_err()
                .to_string()
                .contains(&format!("position {position}"))
        );
    }
    assert_eq!(u.canonical("002.m0").unwrap().to_string(), "2 1");
    assert_eq!(u.parse_quantity("0 m").unwrap().value, 0.0);
}

#[test]
fn case_insensitive_codes() {
    let ucum = ucum().unwrap();
    // "l" and "L" share the case-insensitive code "L"; the first in table
    // order wins, and both mean liter (spec/03 rule 5).
    let tree = ucum.parse_with("MG/DL", Case::Insensitive).unwrap();
    assert_eq!(tree.to_string(), "mg/dl");
    assert_eq!(
        ucum.parse_with("[IU]", Case::Insensitive)
            .unwrap()
            .to_string(),
        "[iU]"
    );
    assert_eq!(
        ucum.parse_with("[IN_I]2", Case::Insensitive)
            .unwrap()
            .to_string(),
        "[in_i]2"
    );
    assert_eq!(
        ucum.parse_with("ug/(24.HR)", Case::Insensitive)
            .unwrap()
            .to_string(),
        "ug/(24.h)"
    );
    assert!(ucum.parse_with("MG/DL", Case::Sensitive).is_err());
}

#[test]
fn every_atom_and_prefixed_metric_atom_resolves_case_insensitively() {
    let ucum = ucum().unwrap();
    fn expected_code(code: &str) -> &str {
        match code {
            "L" => "l",
            "[IU]" => "[iU]",
            _ => code,
        }
    }
    for atom in ucum.atoms() {
        let expected = expected_code(&atom.code);
        for input in [
            atom.code_ci.to_ascii_uppercase(),
            atom.code_ci.to_ascii_lowercase(),
        ] {
            assert_eq!(
                ucum.parse_with(&input, Case::Insensitive)
                    .unwrap()
                    .to_string(),
                expected,
                "{} via {input}",
                atom.code
            );
        }
    }
    for atom in ucum.atoms().iter().filter(|a| a.is_metric) {
        let atom_expected = expected_code(&atom.code);
        for prefix in ucum.prefixes() {
            let ci = format!("{}{}", prefix.code_ci, atom.code_ci);
            let cs = format!("{}{}", prefix.code, atom_expected);
            assert_eq!(
                ucum.parse_with(&ci, Case::Insensitive).unwrap().to_string(),
                cs,
                "{ci}"
            );
        }
    }
}

#[test]
fn expressions_round_trip_through_display() {
    let ucum = ucum().unwrap();
    for expression in [
        "m",
        "mm2",
        "kg.m/s2",
        "/min",
        "/100{WBC}",
        "g/(8.h){shift}",
        "{RBC}/uL",
        "10*3/uL",
        "10^-3",
        "[in_i]2",
        "B[10.nV]",
        "[m/s2/Hz^(1/2)]",
        "mg{total}",
        "4.[pi].10*-7.N/A2",
        "m-1",
        "%[slope]",
    ] {
        assert_eq!(ucum.parse(expression).unwrap().to_string(), expression);
    }
    // A redundant plus sign is dropped.
    assert_eq!(ucum.parse("m+2").unwrap().to_string(), "m2");
}

#[test]
fn display_names() {
    let ucum = ucum().unwrap();
    assert_eq!(ucum.display_name("").unwrap(), "(unity)");
    assert_eq!(ucum.display_name("/s").unwrap(), "1 / (second)");
    assert_eq!(
        ucum.display_name("mg{total}/(8.h)").unwrap(),
        "(milligram) {total} / (8 * (hour))"
    );
    assert_eq!(ucum.display_name("{RBC}").unwrap(), "{RBC}");
    assert_eq!(ucum.display_name("100{cells}").unwrap(), "100 {cells}");
    assert!(ucum.display_name("foo").is_err());
}

#[test]
fn search_is_ordered_and_deterministic() {
    let ucum = ucum().unwrap();
    let found = ucum.search("m");
    assert_eq!(found.first().map(|a| a.code.as_str()), Some("m"));
    assert!(ucum.search("inch").iter().any(|a| a.code == "[in_i]"));
    assert!(ucum.search("ANN_").iter().any(|a| a.code == "a_t"));
    assert_eq!(
        ucum.search("ann").first().map(|a| a.code.as_str()),
        Some("a")
    );
    assert!(ucum.search("[GC").iter().any(|a| a.code == "[G]"));
    assert!(ucum.search("\u{3a9}").iter().any(|a| a.code == "Ohm"));
    assert!(ucum.search("illuminance").iter().any(|a| a.code == "lx"));
    assert!(ucum.search("").is_empty());
    assert!(ucum.search("no such unit anywhere").is_empty());
    let again: Vec<_> = ucum.search("m").iter().map(|a| a.code.clone()).collect();
    assert_eq!(
        found.iter().map(|a| a.code.clone()).collect::<Vec<_>>(),
        again
    );
}

#[test]
fn no_atom_code_ends_in_digit_outside_brackets() {
    let ucum = ucum().unwrap();
    let bad =
        |code: &str| !code.ends_with(']') && code.as_bytes().last().is_some_and(u8::is_ascii_digit);
    for atom in ucum.atoms() {
        assert!(!bad(&atom.code), "atom code {}", atom.code);
        assert!(!bad(&atom.code_ci), "atom code_ci {}", atom.code_ci);
    }
}

#[test]
fn table_metadata() {
    let ucum = ucum().unwrap();
    assert_eq!(ucum.version(), "2.3");
    assert_eq!(ucum.revision_date(), "2026-12-08");
    assert_eq!(ucum.atoms().len(), 320);
    assert_eq!(ucum.atoms().iter().filter(|a| a.is_base).count(), 7);
    assert_eq!(ucum.prefixes().len(), 24);
    assert_eq!(ucum.atom("[in_i]").unwrap().name(), "inch");
    assert_eq!(ucum.atom("[FEU]").unwrap().print_symbol, None);
    assert_eq!(ucum.prefix("k").unwrap().value, 1000.0);
    assert!(ucum.atom("nope").is_none());
    assert!(ucum.prefix("nope").is_none());
    assert!(ucum_core::UCUM_COPYRIGHT_NOTICE.contains("Regenstrief"));
    assert!(ucum_core::ESSENCE_XML.starts_with("<?xml"));
}

#[test]
fn quantities() {
    let ucum = ucum().unwrap();
    let q = ucum.parse_quantity("  35.5 km/h ").unwrap();
    assert_eq!(q, Quantity::new(35.5, "km/h"));
    assert_eq!(ucum.parse_quantity("35.5\u{a0}km/h").unwrap(), q);
    assert_eq!(q.to_string(), "35.5 km/h");
    assert_eq!(ucum.parse_quantity("5").unwrap(), Quantity::new(5.0, "1"));
    assert!(matches!(
        ucum.parse_quantity("abc m"),
        Err(Error::InvalidNumber(_))
    ));
    assert!(matches!(
        ucum.parse_quantity("NaN m"),
        Err(Error::InvalidNumber(_))
    ));
    assert!(matches!(
        ucum.parse_quantity("5 foo"),
        Err(Error::Parse { .. })
    ));
    let m = ucum
        .convert_quantity(&ucum.parse_quantity("36 km/h").unwrap(), "m/s")
        .unwrap();
    assert!(close(m.value, 10.0) && m.unit == "m/s");
    let km = Quantity::new(1.0, "km");
    let unknown = Quantity::new(f64::NAN, "m");
    assert_eq!(ucum.compare(&unknown, &km).unwrap(), None);
    assert_eq!(ucum.compare(&km, &unknown).unwrap(), None);
    assert!(matches!(
        ucum.compare(&unknown, &Quantity::new(1.0, "s")),
        Err(Error::NotCommensurable { .. })
    ));
    assert!(matches!(
        ucum.compare(&Quantity::new(1.0, "s"), &unknown),
        Err(Error::NotCommensurable { .. })
    ));
    assert!(matches!(
        ucum.compare(&Quantity::new(f64::NAN, "bogus"), &km),
        Err(Error::Parse { .. })
    ));
    assert!(matches!(
        ucum.compare(&Quantity::new(f64::INFINITY, "km"), &km),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.compare(&km, &Quantity::new(f64::INFINITY, "km")),
        Err(Error::NonFinite { .. })
    ));
    let m999 = Quantity::new(999.0, "m");
    assert_eq!(ucum.compare(&km, &m999).unwrap(), Some(Ordering::Greater));
    assert_eq!(
        ucum.compare(&Quantity::new(1.0, "m"), &Quantity::new(100.0, "cm"))
            .unwrap(),
        Some(Ordering::Equal)
    );
    assert!(ucum.compare(&km, &Quantity::new(1.0, "s")).is_err());
    let area = ucum
        .multiply(&Quantity::new(2.0, "m"), &Quantity::new(3.0, "cm"))
        .unwrap();
    assert!(close(area.value, 0.06) && area.unit == "m2");
    assert!(close(
        ucum.multiply(&Quantity::new(1e-165, "Ym"), &Quantity::new(1e-165, "Ym"))
            .unwrap()
            .value,
        1e-282
    ));
    assert!(close(
        ucum.multiply(&Quantity::new(1e160, "nm"), &Quantity::new(1e160, "nm"))
            .unwrap()
            .value,
        1e302
    ));
    assert!(close(
        ucum.divide(&Quantity::new(1e200, "nm"), &Quantity::new(1e-115, "km"))
            .unwrap()
            .value,
        1e303
    ));
    assert!(close(
        ucum.divide(&Quantity::new(1e-170, "Ym"), &Quantity::new(1e165, "ym"))
            .unwrap()
            .value,
        1e-287
    ));
    assert!(ucum.multiply(&Quantity::new(1.0, "Cel"), &km).is_err());
    assert!(matches!(
        ucum.divide(&Quantity::new(1.0, "m"), &Quantity::new(0.0, "m")),
        Err(Error::NonFinite { .. })
    ));
    assert!(matches!(
        ucum.divide(&Quantity::new(1.0, "m"), &Quantity::new(f64::INFINITY, "m")),
        Err(Error::NonFinite { .. })
    ));
}

#[test]
fn convenience_functions_use_the_shared_registry() {
    assert!(ucum_core::validate("mg/dL").is_ok());
    assert_eq!(ucum_core::parse("mg/dL").unwrap().to_string(), "mg/dL");
    assert_eq!(
        ucum_core::parse_with("MG/DL", Case::Insensitive)
            .unwrap()
            .to_string(),
        "mg/dl"
    );
    assert_eq!(
        ucum_core::parse_quantity("36 km/h").unwrap(),
        Quantity::new(36.0, "km/h")
    );
    assert_eq!(
        "mg/dL"
            .parse::<ucum_core::ast::Expression>()
            .unwrap()
            .to_string(),
        "mg/dL"
    );
    assert!("".parse::<ucum_core::ast::Expression>().is_err());
    assert_eq!(
        "36 km/h".parse::<Quantity>().unwrap(),
        Quantity::new(36.0, "km/h")
    );
    assert!("nope m".parse::<Quantity>().is_err());
    assert_eq!(ucum_core::convert(1.0, "km", "m").unwrap(), 1000.0);
    assert_eq!(ucum_core::canonical("km").unwrap().unit(), "m");
    assert!(ucum_core::is_commensurable("km", "[mi_i]").unwrap());
    assert_eq!(ucum_core::display_name("km").unwrap(), "(kilometer)");
    assert!(ucum_core::validate("mg/12h").is_err());
    assert!(!ucum_core::is_commensurable("km", "s").unwrap());
}

#[test]
fn comparing_in_either_order_agrees() {
    // spec/04 rule 9
    let ucum = ucum().unwrap();
    let q = Quantity::new;
    for (a, b, expected) in [
        (q(37.0, "Cel"), q(98.6, "[degF]"), Ordering::Equal),
        (q(1.0, "[in_i]"), q(2.54, "cm"), Ordering::Equal),
        (q(0.1, "[ft_i]"), q(1.2, "[in_i]"), Ordering::Greater),
        // Rounding makes each of these greater than the other.
        (q(48.9, "[ft_i]"), q(14.90472, "m"), Ordering::Equal),
        (q(14.90472, "m"), q(48.9, "[ft_i]"), Ordering::Equal),
        (q(7.0, "[pH]"), q(8.0, "[pH]"), Ordering::Less),
        (q(7.0, "[pH]"), q(100.0, "nmol/L"), Ordering::Equal),
        // In nanometers, 1e305 km is not finite; in kilometers, both are.
        (q(1e305, "km"), q(1.0, "nm"), Ordering::Greater),
    ] {
        assert_eq!(ucum.compare(&a, &b).unwrap(), Some(expected), "{a} {b}");
    }
    let (body, same) = (q(37.0, "Cel"), q(98.6, "[degF]"));
    assert_eq!(ucum.compare(&same, &body).unwrap(), Some(Ordering::Equal));
    // A greater pH is a smaller concentration: the first unit's order holds.
    let (ph, umol) = (q(7.0, "[pH]"), q(1.0, "umol/L"));
    assert_eq!(ucum.compare(&ph, &umol).unwrap(), Some(Ordering::Greater));
    assert_eq!(ucum.compare(&umol, &ph).unwrap(), Some(Ordering::Greater));
    // Equal one way is enough, also where the scales run opposite ways:
    // 0.2 [pH] in mol/L does not convert back to exactly 0.2.
    for i in 1..140 {
        let ph = q(f64::from(i) / 10.0, "[pH]");
        let molar = ucum.convert_quantity(&ph, "mol/L").unwrap();
        for (a, b) in [(&ph, &molar), (&molar, &ph)] {
            assert_eq!(
                ucum.compare(a, b).unwrap(),
                Some(Ordering::Equal),
                "{a} {b}"
            );
        }
    }
    for i in 1..500 {
        let feet = f64::from(i) / 10.0;
        let (a, b) = (q(feet, "[ft_i]"), q(feet * 12.0, "[in_i]"));
        let one = ucum.compare(&a, &b).unwrap().unwrap();
        let other = ucum.compare(&b, &a).unwrap().unwrap();
        assert_eq!(one, other.reverse(), "{a} {b}");
    }
}

#[test]
fn special_unit_misuse_explains_itself() {
    use ucum_core::SpecialUnitMisuse as Misuse;
    for (misuse, words) in [
        (Misuse::Exponent, "power"),
        (Misuse::Inverted, "inverted"),
        (Misuse::Multiple, "at most one"),
        (Misuse::WithDimensionedUnit, "scaled by"),
        (Misuse::NoRatioScale, "ratio scale"),
    ] {
        assert!(misuse.to_string().contains(words), "{misuse:?}");
    }
}

#[test]
fn number_formatting() {
    assert_eq!(format_number(f64::MAX), "1.79769313486232e308");
    assert_eq!(format_number(-f64::MAX), "-1.79769313486232e308");
    assert_eq!(format_number(f64::from_bits(1)), "4.94065645841247e-324");
    assert_eq!(format_number(f64::MIN_POSITIVE), "2.2250738585072e-308");
    assert_eq!(format_number(98.59999999999997), "98.6");
    assert_eq!(format_number(0.0063), "0.0063");
    assert_eq!(format_number(1e-6), "0.000001");
    assert_eq!(
        format_number(f64::from_bits(1e-6_f64.to_bits() - 1)),
        "0.000001"
    );
    assert_eq!(format_number(1e20), "100000000000000000000");
    assert_eq!(
        format_number(f64::from_bits(1e21_f64.to_bits() - 1)),
        "1e21"
    );
    assert_eq!(format_number(1e24), "1e24");
    assert_eq!(format_number(1e-7), "1e-7");
    assert_eq!(format_number(0.0), "0");
    assert_eq!(format_number(-0.0), "0");
    assert_eq!(format_number(-2.5), "-2.5");
    assert_eq!(format_number(f64::INFINITY), "inf");
    assert_eq!(format_number(f64::NEG_INFINITY), "-inf");
    assert_eq!(format_number(f64::NAN), "NaN");
}

const TINY: &str = r#"<?xml version="1.0"?>
<root version="t" revision-date="d">
  <prefix Code="k" CODE="K"><name>kilo</name><printSymbol>k</printSymbol><value value="1e3">1000</value></prefix>
  <base-unit Code="m" CODE="M" dim="L"><name>meter</name><printSymbol>m</printSymbol><property>length</property></base-unit>
  UNITS
</root>"#;

fn tiny(units: &str) -> Result<Ucum, EssenceError> {
    Ucum::from_xml(&TINY.replace("UNITS", units))
}

#[test]
fn prefix_length_uses_the_selected_case_convention() {
    let table = tiny(
        r#"
        <prefix Code="long" CODE="X"><value value="2"/></prefix>
        <prefix Code="b" CODE="XY"><value value="3"/></prefix>
        <base-unit Code="ym" CODE="YM" dim="Y"/>"#,
    )
    .unwrap();
    // X + YM and XY + M are both valid. XY is longer (spec/03 rule 2).
    assert_eq!(
        table
            .parse_with("xym", Case::Insensitive)
            .unwrap()
            .to_string(),
        "bm"
    );
    assert_eq!(table.parse("longym").unwrap().to_string(), "longym");
}

#[test]
fn long_definition_chains_resolve_or_report_a_cycle() {
    // XML depth and group depth are both small. Only the number of
    // forward references grows (spec/01 rule 4, spec/07 rule 4).
    let mut units = String::new();
    for n in 0..4096 {
        units.push_str(&format!(
            r#"<unit Code="[u{n}]" CODE="[U{n}]"><value Unit="1.([u{}])"/></unit>"#,
            n + 1
        ));
    }
    let last = |unit: &str| {
        format!(r#"<unit Code="[u4096]" CODE="[U4096]"><value Unit="{unit}"/></unit>"#)
    };
    let table = tiny(&format!("{units}{}", last("km"))).unwrap();
    assert_eq!(table.convert(1.0, "[u0]", "m").unwrap(), 1000.0);
    assert_eq!(
        tiny(&format!("{units}{}", last("[u1]"))).unwrap_err(),
        EssenceError::Cycle("[u1]".into())
    );
}

#[test]
fn loading_other_tables() {
    let ok = tiny(r#"<unit Code="ft" CODE="FT" isMetric="no" class="x"><name>foot</name><property>length</property><value Unit="m" UNIT="M" value="0.3048">0.3048</value></unit>"#).unwrap();
    assert_eq!(ok.version(), "t");
    assert_eq!(ok.convert(1.0, "ft", "km").unwrap(), 0.0003048);
    assert!(ok.validate("kft").is_err());

    let cycle = tiny(
        r#"<unit Code="a" CODE="A" isMetric="no" class="x"><name>a</name><property>p</property><value Unit="b" UNIT="B" value="1">1</value></unit>
        <unit Code="b" CODE="B" isMetric="no" class="x"><name>b</name><property>p</property><value Unit="a" UNIT="A" value="1">1</value></unit>"#,
    );
    assert!(matches!(cycle, Err(EssenceError::Cycle(_))), "{cycle:?}");

    let unknown_function = tiny(
        r#"<unit Code="x" CODE="X" isMetric="no" isSpecial="yes" class="x"><name>x</name><property>p</property><value Unit="f(1 m)" UNIT="F(1 M)"><function name="nope" value="1" Unit="m"/></value></unit>"#,
    );
    assert!(matches!(
        unknown_function,
        Err(EssenceError::UnknownFunction { .. })
    ));

    let bad_definition = tiny(
        r#"<unit Code="x" CODE="X" isMetric="no" class="x"><name>x</name><property>p</property><value Unit="m//m" UNIT="M" value="1">1</value></unit>"#,
    );
    assert!(matches!(
        bad_definition,
        Err(EssenceError::InvalidDefinition { .. })
    ));

    let duplicate = tiny(
        r#"<unit Code="m" CODE="M" isMetric="no" class="x"><name>m</name><property>p</property><value Unit="1" UNIT="1" value="1">1</value></unit>"#,
    );
    assert!(matches!(duplicate, Err(EssenceError::DuplicateCode(_))));

    let zero_scale = tiny(
        r#"<unit Code="z" CODE="Z" isMetric="no" class="x"><name>z</name><property>p</property><value Unit="m" UNIT="M" value="0">0</value></unit>"#,
    );
    assert!(matches!(
        zero_scale,
        Err(EssenceError::InvalidNumber { .. })
    ));

    let missing_fn = tiny(
        r#"<unit Code="sp" CODE="SP" isMetric="no" isSpecial="yes" class="x"><name>sp</name><property>p</property><value Unit="m" UNIT="M"/></unit>"#,
    );
    assert!(matches!(
        missing_fn,
        Err(EssenceError::Missing {
            field: "function",
            ..
        })
    ));

    let decimal_fn = tiny(
        r#"<extra>ignored</extra>
        <unit Code="c" CODE="C" isMetric="no" class="x"><name>c</name><property>t</property><value Unit="Cel(0.001 m)"><function name="Cel" value="0.001" Unit="m"/></value></unit>"#,
    )
    .unwrap();
    assert!(decimal_fn.atom("c").unwrap().is_special);
    assert_eq!(decimal_fn.convert(0.0, "c", "m").unwrap(), 0.27315);

    let dup_prefix = tiny(r#"<prefix Code="k" CODE="K"><value value="1000"/></prefix>"#);
    assert!(matches!(dup_prefix, Err(EssenceError::DuplicateCode(_))));

    let missing_prefix_val = tiny(r#"<prefix Code="x" CODE="X"/>"#);
    assert!(matches!(
        missing_prefix_val,
        Err(EssenceError::Missing { field: "value", .. })
    ));

    let missing_unit_val = tiny(r#"<unit Code="x" CODE="X"/>"#);
    assert!(matches!(
        missing_unit_val,
        Err(EssenceError::Missing { field: "value", .. })
    ));

    let special_ref = tiny(
        r#"<unit Code="c" CODE="C" isSpecial="yes"><value Unit="m"><function name="Cel" value="1" Unit="m"/></value></unit>
        <unit Code="x" CODE="X"><value Unit="c"/></unit>"#,
    );
    assert!(matches!(
        special_ref,
        Err(EssenceError::InvalidDefinition { .. })
    ));

    let special_fn_misuse = tiny(
        r#"<unit Code="c" CODE="C" isSpecial="yes"><value Unit="m"><function name="Cel" value="1" Unit="m"/></value></unit>
        <unit Code="x" CODE="X" isSpecial="yes"><value Unit="c2"><function name="Cel" value="1" Unit="c2"/></value></unit>"#,
    );
    assert!(matches!(
        special_fn_misuse,
        Err(EssenceError::InvalidDefinition { .. })
    ));

    let def_overflow = tiny(r#"<unit Code="x" CODE="X"><value Unit="m2147483647.m"/></unit>"#);
    assert!(matches!(
        def_overflow,
        Err(EssenceError::InvalidDefinition { .. })
    ));

    let wrong_root = Ucum::from_xml("<wrong/>").unwrap_err();
    assert!(wrong_root.to_string().contains("<wrong>"));

    let xml_err = Ucum::from_xml("<root").unwrap_err();
    assert!(matches!(xml_err, EssenceError::Xml(_)));
    assert!(std::error::Error::source(&xml_err).is_some());
    assert!(xml_err.to_string().starts_with("essence table:"));
    let wrapped: Error = xml_err.clone().into();
    assert!(std::error::Error::source(&wrapped).is_some());
    assert_eq!(wrapped.to_string(), xml_err.to_string());

    for error in [
        cycle.unwrap_err(),
        unknown_function.unwrap_err(),
        bad_definition.unwrap_err(),
        duplicate.unwrap_err(),
        dup_prefix.unwrap_err(),
        missing_prefix_val.unwrap_err(),
        missing_unit_val.unwrap_err(),
        zero_scale.unwrap_err(),
        missing_fn.unwrap_err(),
        special_ref.unwrap_err(),
        special_fn_misuse.unwrap_err(),
        def_overflow.unwrap_err(),
        wrong_root,
    ] {
        assert!(error.to_string().starts_with("essence table:"), "{error}");
        assert!(std::error::Error::source(&error).is_none());
    }
    assert!(std::error::Error::source(&ucum().unwrap().validate("").unwrap_err()).is_some());

    let u = ucum().unwrap();
    for err in [
        u.canonical("Cel2").unwrap_err(),
        u.canonical("/Cel").unwrap_err(),
        u.canonical("Cel.[degF]").unwrap_err(),
        u.convert(1.0, "Cel/s", "K/s").unwrap_err(),
        u.canonical("Cel").unwrap_err(),
        u.canonical("m2147483647.m").unwrap_err(),
    ] {
        assert!(!err.to_string().is_empty());
        assert!(std::error::Error::source(&err).is_none());
    }
}

#[test]
fn special_conversions_keep_representable_results() {
    let u = ucum().unwrap();
    for (x, from, to, expected) in [
        (1e-15, "Cel", "Cel", 1e-15),
        (1e-15, "Cel", "fCel", 1.0),
        (330.0, "[pH]", "10*-330.mol/l", 1.0),
        (1.0, "10*-330.mol/l", "[pH]", 330.0),
        (310.0, "B[W]", "B[kW]", 307.0),
        (400.0, "B", "B", 400.0),
        (400.0, "B", "Np", 400.0 * std::f64::consts::LN_10),
        (
            1.0,
            "10*-330.999999999999.999999999999",
            "1",
            9.99999999998e-307,
        ),
        (1.0, "10*330/[pi]60", "1", 1.48254415983718e300),
    ] {
        let direct = u.convert(x, from, to).unwrap();
        assert!(
            (direct / expected - 1.0).abs() < 1e-12,
            "{x} {from} -> {to}: {direct}"
        );
        assert_eq!(u.converter(from, to).unwrap().convert(x).unwrap(), direct);
    }
    let sqrt = "[m/s2/Hz^(1/2)]";
    assert!(u.convert(-1.0, sqrt, sqrt).is_err());
    assert_eq!(u.convert(2.0, sqrt, sqrt).unwrap(), 2.0);
}

#[test]
fn comparison_checks_both_domains_and_uses_the_finite_direction() {
    let u = ucum().unwrap();
    let hot = Quantity::new(1e308, "1000.Cel");
    let hotter = Quantity::new(1e308, "1000.[degF]");
    assert!(matches!(
        u.compare(&hot, &hotter),
        Err(Error::NonFinite { .. })
    ));
    let a = Quantity::new(1e308, "km");
    let b = Quantity::new(1.0, "m");
    assert_eq!(u.compare(&a, &b).unwrap(), Some(Ordering::Greater));
    assert_eq!(u.compare(&b, &a).unwrap(), Some(Ordering::Less));
    let a = Quantity::new(-1.0, "[m/s2/Hz^(1/2)]");
    let b = Quantity::new(1.0, "m2/s3");
    for (x, y) in [(&a, &b), (&b, &a)] {
        assert!(matches!(u.compare(x, y), Err(Error::NonFinite { .. })));
    }
    assert!(matches!(
        u.compare(&Quantity::new(1.0, "0.m"), &Quantity::new(1.0, "m")),
        Err(Error::NonFinite { .. })
    ));
}

#[test]
fn scaling_subnormals_preserves_their_significands() {
    // spec/04 rules 8 and 11. The smallest subnormal is exactly 2^-1074.
    let u = ucum().unwrap();
    let tiny = f64::from_bits(1);
    let expected = 4.940_656_458_412_465;
    for sign in [-1.0, 1.0] {
        let value = sign * tiny;
        let direct = u.convert(value, "10*324.m", "m").unwrap();
        assert!((direct - sign * expected).abs() < 1e-14);
        assert_eq!(
            u.converter("10*324.m", "m")
                .unwrap()
                .convert(value)
                .unwrap(),
            direct
        );
        assert_eq!(u.convert(value, "rad", "%[slope]").unwrap(), value * 100.0);
    }
}

#[test]
fn extreme_special_scales_preserve_range_and_domain() {
    // spec/05 rules 1-2, spec/04 rule 11
    let u = ucum().unwrap();
    let sqrt = "[m/s2/Hz^(1/2)]";
    for (value, from, to, expected) in [
        (1.0, "10*-400.B", "10*-400.Np", std::f64::consts::LN_10),
        (
            1.0,
            "10*-2147483648.B",
            "10*-2147483648.Np",
            std::f64::consts::LN_10,
        ),
        (1.0, "10*400.B", "10*400.Np", std::f64::consts::LN_10),
        (1.0, "10*400.B[W]", "10*400.B[kW]", 1.0),
        (1e-100, "10*-300.rad", "10*-300.%[slope]", 1e-98),
        (-1e-100, "10*-300.%[slope]", "10*-300.rad", -1e-102),
        (1.0, "10*-2147483648.rad", "10*-2147483648.%[slope]", 100.0),
        (1.0, "10*-2147483648.%[slope]", "10*-2147483648.rad", 0.01),
        (1e-20, "10*-300.[p'diop]", "10*-300.rad", 1e-22),
        (-1e-20, "10*-300.rad", "10*-300.[p'diop]", -1e-18),
        (1.1e308, "K", "10.[degF]", 1.98e307),
        (-1.6e308, "[degRe]", "10.K", -2e307),
        (1.6e308, "[degRe]", "10.[degF]", 3.6e307),
        (1.1e308, "Cel", "10.[degF]", 1.98e307),
        (1e-15, "Cel", "[degRe]", 8e-16),
        (-1e-15, "[degRe]", "Cel", -1.25e-15),
        (1.0, "10*-400.Cel", "10*-400.[degRe]", 0.8),
        (1.0, "10*-2147483648.Cel", "10*-2147483648.[degRe]", 0.8),
        (-1.0, "10*400.[degRe]", "10*400.Cel", -1.25),
        (1e-200, sqrt, "10*-300.m2/s3", 1e-100),
        (1e200, sqrt, "10*300.m2/s3", 1e100),
        (1e-100, "10*-300.m2/s3", sqrt, 1e-200),
        (1e100, "10*300.m2/s3", sqrt, 1e200),
        (4e-101, "10*-301.m2/s3", sqrt, 2e-201),
        (2.0, "10*-200.[m/s2/Hz^(1/2)]", "10*-400.m2/s3", 4.0),
    ] {
        let result = u.convert(value, from, to).unwrap();
        assert!(
            (result / expected - 1.0).abs() < 1e-12,
            "{from} -> {to}: {result}"
        );
        assert_eq!(
            u.converter(from, to).unwrap().convert(value).unwrap(),
            result
        );
    }
    for (from, to) in [("K", "[degF]"), ("[degRe]", "K"), ("rad", "%[slope]")] {
        assert!(matches!(
            u.convert(1.6e308, from, to),
            Err(Error::NonFinite { .. })
        ));
        let converter = u.converter(from, to).unwrap();
        assert!(matches!(
            converter.convert(1.6e308),
            Err(Error::NonFinite { .. })
        ));
    }
    for (from, to) in [
        ("10*-300.m2/s3", sqrt),
        ("10*-300.[m/s2/Hz^(1/2)]", "m2/s3"),
    ] {
        assert!(matches!(
            u.convert(-1e-100, from, to),
            Err(Error::NonFinite { .. })
        ));
        let converter = u.converter(from, to).unwrap();
        assert!(matches!(
            converter.convert(-1e-100),
            Err(Error::NonFinite { .. })
        ));
        assert_eq!(converter.convert(0.0).unwrap(), 0.0);
    }
}

#[test]
fn logarithmic_levels_never_compare_equal_to_proper_zero() {
    // spec/04 rule 9 and spec/05 rule 1. A finite level always represents
    // a positive quantity, even if the conversion rounds to zero.
    let u = ucum().unwrap();
    for (value, unit, proper, order) in [
        (-400.0, "B", "1", Ordering::Greater),
        (-4000.0, "dB", "1", Ordering::Greater),
        (-800.0, "Np", "1", Ordering::Greater),
        (-1100.0, "bit_s", "1", Ordering::Greater),
        (-400.0, "B[W]", "W", Ordering::Greater),
        (-800.0, "B[V]", "V", Ordering::Greater),
        (0.0, "B", "10*400", Ordering::Greater),
        (400.0, "[pH]", "mol/L", Ordering::Less),
        (400.0, "[hp'_X]", "1", Ordering::Less),
    ] {
        let level = Quantity::new(value, unit);
        assert_eq!(u.convert(value, unit, proper).unwrap(), 0.0);
        for reference in [0.0, -0.0, -1.0] {
            let other = Quantity::new(reference, proper);
            assert_eq!(
                u.compare(&level, &other).unwrap(),
                Some(order),
                "{level} vs {other}"
            );
            assert_eq!(
                u.compare(&other, &level).unwrap(),
                Some(Ordering::Less),
                "{other} vs {level}"
            );
        }
    }
}

#[test]
fn logarithmic_comparison_checks_inputs_before_using_the_positive_domain() {
    // spec/04 rule 9. Even when neither conversion fits, the sign is known.
    let u = ucum().unwrap();
    let zero = Quantity::new(0.0, "1");
    let huge = Quantity::new(400.0, "B");
    assert!(u.convert_quantity(&huge, "1").is_err());
    assert!(u.convert_quantity(&zero, "B").is_err());
    assert_eq!(u.compare(&huge, &zero).unwrap(), Some(Ordering::Greater));
    assert_eq!(u.compare(&zero, &huge).unwrap(), Some(Ordering::Less));

    for (q, other) in [
        (Quantity::new(f64::NAN, "B"), &zero),
        (Quantity::new(f64::NAN, "1"), &huge),
    ] {
        assert_eq!(u.compare(&q, other).unwrap(), None);
        assert_eq!(u.compare(other, &q).unwrap(), None);
    }
    for (q, other) in [
        (Quantity::new(f64::NEG_INFINITY, "1"), &huge),
        (Quantity::new(f64::INFINITY, "B"), &zero),
    ] {
        assert!(matches!(u.compare(&q, other), Err(Error::NonFinite { .. })));
        assert!(matches!(u.compare(other, &q), Err(Error::NonFinite { .. })));
    }
    assert!(matches!(
        u.compare(&zero, &Quantity::new(400.0, "[pH]")),
        Err(Error::NotCommensurable { .. })
    ));
    // Positive proper inputs still use the conversion, including subnormals.
    let tiny = Quantity::new(-400.0, "B");
    let least = Quantity::new(f64::from_bits(1), "1");
    assert_eq!(u.compare(&tiny, &least).unwrap(), Some(Ordering::Less));
    assert_eq!(u.compare(&least, &tiny).unwrap(), Some(Ordering::Greater));
}

#[test]
fn comparison_does_not_equate_lost_values_to_zero() {
    // spec/04 rule 9
    let u = ucum().unwrap();
    for (x, a, y, b) in [
        (1.0, "m", 0.0, "10*400.m"),
        (2.0, "m", 0.0, "10*400.m"),
        (1e-310, "m", 0.0, "Ym"),
        (1e-15, "Cel", 273.15, "K"),
    ] {
        for (sign, order) in [(1.0, Ordering::Greater), (-1.0, Ordering::Less)] {
            let left = Quantity::new(x * sign, a);
            let right = Quantity::new(y, b);
            assert_eq!(u.compare(&left, &right).unwrap(), Some(order));
            assert_eq!(u.compare(&right, &left).unwrap(), Some(order.reverse()));
        }
    }
}

#[test]
fn logarithmic_scale_factors_are_exact_values() {
    // hp'_Q is a homeopathic potency in steps of 50 000; ld is log base 2.
    let ucum = ucum().unwrap();
    let q = ucum.convert(1.0, "[hp'_Q]", "[hp'_X]").unwrap();
    assert!((q - 50_000f64.log10()).abs() < 1e-12, "{q}");
    let bit = ucum.convert(1.0, "bit_s", "B").unwrap();
    assert!((bit - std::f64::consts::LOG10_2).abs() < 1e-12, "{bit}");
}

#[test]
fn a_comment_may_not_end_in_a_hyphen() {
    // XML 1.0 section 2.5: `--->` is not well formed.
    let error = Ucum::from_xml("<!-- a ---><root/>").unwrap_err();
    assert!(error.to_string().contains("comment"), "{error}");
}
