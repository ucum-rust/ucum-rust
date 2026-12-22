//! The UCUM unit table, read from `ucum-essence.xml` (spec/07).
//!
//! The crate embeds the official file byte for byte (`ucum-core/data/ucum-essence.xml`)
//! and reads it when the registry is first used. The table's content is the
//! UCUM Work, used under the UCUM License, Version 1.1
//! (`ucum-core/data/UCUM-LICENSE.md`, <https://unitsofmeasure.org/license>); it is not
//! modified, and no derivative table is shipped.

use crate::error::EssenceError;
use crate::xml::{self, Element};

/// The official table, embedded unmodified (spec/07 rule 1).
pub const ESSENCE_XML: &str = include_str!("../data/ucum-essence.xml");

/// The notice the UCUM License requires alongside the table: copyright,
/// license reference, disclaimer, and license URL (spec/07 rule 2). This is
/// the boilerplate from the license's appendix.
pub const UCUM_COPYRIGHT_NOTICE: &str = "Copyright 1999-2024 Regenstrief Institute, Inc. All rights reserved. Licensed under the UCUM License, Version 1.1 (the \"License\"); you may not use this file except in compliance with the License. You may obtain a copy of the License at https://unitsofmeasure.org/license. Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an \"AS IS\" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for the specific language governing permissions and limitations under the License.";

/// A prefix such as `k` (kilo) or `Ki` (kibi).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Prefix {
    /// The case-sensitive code, e.g. `da`.
    pub code: String,
    /// The case-insensitive code, e.g. `DA`.
    pub code_ci: String,
    /// The name, e.g. `deka`.
    pub name: String,
    /// The print symbol, e.g. `da` or `μ`.
    pub print_symbol: String,
    /// The factor the prefix multiplies an atom by.
    pub value: f64,
    /// That factor as written in the table, e.g. `1e-6`.
    pub value_text: String,
}

/// A special function that defines a unit on a non-ratio scale (spec/05).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct FunctionDefinition {
    /// The function name in the table, e.g. `Cel` or `lgTimes2`.
    pub name: String,
    /// The scalar of the function's proper unit.
    pub value: f64,
    /// That scalar as written in the table.
    pub(crate) value_text: String,
    /// The function's proper unit, e.g. `K` or `10*-5.Pa`.
    pub unit: String,
}

/// How a non-base atom is defined.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Definition {
    /// The defining unit expression (case-sensitive), e.g. `kg.m/s2`.
    /// For special units this is the table's informal `f(x u)` text.
    pub unit: String,
    /// The defining unit expression (case-insensitive).
    pub unit_ci: String,
    /// The defining factor; 1 when the table gives none.
    pub value: f64,
    /// The defining factor as written in the table.
    pub value_text: String,
    /// The conversion function, for special units only.
    pub function: Option<FunctionDefinition>,
}

/// A unit atom: one of the seven base units or a defined unit.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Atom {
    /// The case-sensitive code, e.g. `[in_i]`.
    pub code: String,
    /// The case-insensitive code, e.g. `[IN_I]`.
    pub code_ci: String,
    /// Names, the first being the main one; some units have several.
    pub names: Vec<String>,
    /// The print symbol, when the table gives one.
    pub print_symbol: Option<String>,
    /// The kind of quantity, e.g. `length`.
    pub property: String,
    /// The table's class, e.g. `si` or `clinical`; base units have none.
    pub class: Option<String>,
    /// Whether this is one of the seven base units.
    pub is_base: bool,
    /// For a base unit, its dimension letter (`L`, `T`, `M`, `A`, `C`, `Q`, `F`).
    pub dimension: Option<char>,
    /// Whether the atom accepts a prefix.
    pub is_metric: bool,
    /// Whether the atom is on a non-ratio scale (spec/05).
    pub is_special: bool,
    /// Whether the atom is arbitrary, i.e. procedure-defined (spec/06).
    pub is_arbitrary: bool,
    /// How the atom is defined; `None` for base units.
    pub definition: Option<Definition>,
}

impl Atom {
    /// The main name, e.g. `meter`.
    pub fn name(&self) -> &str {
        self.names.first().map_or("", String::as_str)
    }
}

/// The parsed table.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Essence {
    pub(crate) version: String,
    pub(crate) revision_date: String,
    pub(crate) prefixes: Vec<Prefix>,
    pub(crate) atoms: Vec<Atom>,
}

fn required<'a>(
    element: &'a Element,
    field: &'static str,
    label: &str,
) -> Result<&'a str, EssenceError> {
    element
        .attribute(field)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| EssenceError::Missing {
            element: label.to_string(),
            field,
        })
}

fn number(text: &str, code: &str) -> Result<f64, EssenceError> {
    let trimmed = text.trim();
    match trimmed.parse::<f64>() {
        Ok(value) if value.is_finite() && value > 0.0 => Ok(value),
        _ => Err(EssenceError::InvalidNumber {
            code: code.to_string(),
            text: text.to_string(),
        }),
    }
}

fn child_text(element: &Element, name: &str) -> Option<String> {
    element.element(name).map(Element::text)
}

fn non_empty_child_text(element: &Element, name: &str) -> Option<String> {
    child_text(element, name).filter(|text| !text.is_empty())
}

pub(crate) fn parse(xml_text: &str) -> Result<Essence, EssenceError> {
    let root = xml::parse(xml_text)?;
    if root.name != "root" {
        return Err(EssenceError::UnexpectedRoot(root.name));
    }
    let mut essence = Essence {
        version: root.attribute("version").unwrap_or("").to_string(),
        revision_date: root.attribute("revision-date").unwrap_or("").to_string(),
        prefixes: Vec::new(),
        atoms: Vec::new(),
    };
    for element in root.elements() {
        match element.name.as_str() {
            "prefix" => essence.prefixes.push(prefix(element)?),
            "base-unit" => essence.atoms.push(base_unit(element)?),
            "unit" => essence.atoms.push(unit(element)?),
            _ => {}
        }
    }
    Ok(essence)
}

fn prefix(element: &Element) -> Result<Prefix, EssenceError> {
    let code = required(element, "Code", "prefix")?.to_string();
    let label = format!("prefix {code}");
    let code_ci = required(element, "CODE", &label)?.to_string();
    let value_element = element
        .element("value")
        .ok_or_else(|| EssenceError::Missing {
            element: label.clone(),
            field: "value",
        })?;
    let value_text = required(value_element, "value", &label)?.to_string();
    Ok(Prefix {
        value: number(&value_text, &code)?,
        name: child_text(element, "name").unwrap_or_default(),
        print_symbol: child_text(element, "printSymbol").unwrap_or_default(),
        code,
        code_ci,
        value_text,
    })
}

fn base_unit(element: &Element) -> Result<Atom, EssenceError> {
    let code = required(element, "Code", "base-unit")?.to_string();
    let label = format!("base-unit {code}");
    let code_ci = required(element, "CODE", &label)?.to_string();
    let dimension = required(element, "dim", &label)?.chars().next();
    Ok(Atom {
        names: element.elements_named("name").map(Element::text).collect(),
        print_symbol: non_empty_child_text(element, "printSymbol"),
        property: child_text(element, "property").unwrap_or_default(),
        class: None,
        is_base: true,
        dimension,
        is_metric: true,
        is_special: false,
        is_arbitrary: false,
        definition: None,
        code,
        code_ci,
    })
}

fn unit(element: &Element) -> Result<Atom, EssenceError> {
    let code = required(element, "Code", "unit")?.to_string();
    let label = format!("unit {code}");
    let code_ci = required(element, "CODE", &label)?.to_string();
    let flag = |name: &str| element.attribute(name) == Some("yes");
    let value = element
        .element("value")
        .ok_or_else(|| EssenceError::Missing {
            element: label.clone(),
            field: "value",
        })?;
    let function = match value.element("function") {
        Some(function) => {
            let text = required(function, "value", &label)?;
            Some(FunctionDefinition {
                name: required(function, "name", &label)?.to_string(),
                value: number(text, &code)?,
                value_text: text.to_string(),
                unit: required(function, "Unit", &label)?.to_string(),
            })
        }
        None => None,
    };
    let is_special = flag("isSpecial");
    if is_special && function.is_none() {
        return Err(EssenceError::Missing {
            element: label,
            field: "function",
        });
    }
    let value_text = value.attribute("value").unwrap_or("1").to_string();
    let definition = Definition {
        unit: required(value, "Unit", &label)?.to_string(),
        unit_ci: value.attribute("UNIT").unwrap_or("").to_string(),
        value: number(&value_text, &code)?,
        value_text,
        function,
    };
    Ok(Atom {
        names: element.elements_named("name").map(Element::text).collect(),
        print_symbol: non_empty_child_text(element, "printSymbol"),
        property: child_text(element, "property").unwrap_or_default(),
        class: element.attribute("class").map(str::to_string),
        is_base: false,
        dimension: None,
        is_metric: flag("isMetric"),
        is_special: is_special || definition.function.is_some(),
        is_arbitrary: flag("isArbitrary"),
        definition: Some(definition),
        code,
        code_ci,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_table_parses() {
        let essence = parse(ESSENCE_XML).unwrap();
        assert_eq!(essence.version, "2.2");
        assert_eq!(essence.revision_date, "2024-06-17");
        assert_eq!(essence.prefixes.len(), 20 + 4); // SI and binary
        assert_eq!(essence.atoms.iter().filter(|a| a.is_base).count(), 7);
        assert!(essence.atoms.len() > 300);
        let water = essence.atoms.iter().find(|a| a.code == "m[H2O]").unwrap();
        assert_eq!(water.print_symbol.as_deref(), Some("m H2O"));
        let micro = essence.prefixes.iter().find(|p| p.code == "u").unwrap();
        assert_eq!(micro.print_symbol, "\u{3bc}");
        let ampere = essence.atoms.iter().find(|a| a.code == "A").unwrap();
        assert_eq!(ampere.name(), "amp\u{e8}re");
        let feu = essence.atoms.iter().find(|a| a.code == "[FEU]").unwrap();
        assert_eq!(feu.print_symbol, None);
    }

    #[test]
    fn rejects_wrong_root_and_missing_fields() {
        assert!(matches!(
            parse("<x/>"),
            Err(EssenceError::UnexpectedRoot(_))
        ));
        assert!(matches!(
            parse("<root><prefix/></root>"),
            Err(EssenceError::Missing { .. })
        ));
        assert!(matches!(
            parse(r#"<root><prefix Code="" CODE="K"><value value="1000"/></prefix></root>"#),
            Err(EssenceError::Missing { .. })
        ));
        assert!(matches!(
            parse(r#"<root><prefix Code="k" CODE="K"><value value="x"/></prefix></root>"#),
            Err(EssenceError::InvalidNumber { .. })
        ));
        assert!(matches!(
            parse(r#"<root><prefix Code="k" CODE="K"><value value="0"/></prefix></root>"#),
            Err(EssenceError::InvalidNumber { .. })
        ));
        assert!(matches!(
            parse(
                r#"<root><unit Code="x" CODE="X" isSpecial="yes"><value Unit="m"/></unit></root>"#
            ),
            Err(EssenceError::Missing {
                field: "function",
                ..
            })
        ));
        assert!(parse("<root").is_err());
    }
}
