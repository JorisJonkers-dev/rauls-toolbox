// SPDX-License-Identifier: GPL-3.0-only

//! The versions that milestones and tags name.
//!
//! The rule for a milestone stands a second time in `.github/workflows/release-labels.yml`, which
//! runs without a build of this repository.

/// The products that have versions of their own: the id, the title, and the start of the tags
/// that release-please gives them. Foundations has no version (docs/adr/0058).
pub const PRODUCTS: &[(&str, &str, &str)] = &[
    ("raul", "Raul", "raul-v"),
    ("engine", "Engine", "nvengine-v"),
];

/// A version of a product.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    /// The id of the product, one of [`PRODUCTS`].
    pub product: &'static str,
    /// Its numbers, two or three.
    numbers: Vec<u32>,
}

impl Version {
    /// The numbers with dots, as the milestone names them.
    pub fn text(&self) -> String {
        let numbers: Vec<String> = self.numbers.iter().map(u32::to_string).collect();
        numbers.join(".")
    }

    /// The label that an issue of this version carries.
    pub fn label(&self) -> String {
        format!("release:{}-{}", self.product, self.text())
    }
}

/// Two or three numbers with dots between them.
fn numbers(text: &str) -> Option<Vec<u32>> {
    let plain = |part: &str| {
        let digits = !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
        let one_way_to_write_it = part == "0" || !part.starts_with('0');
        (digits && one_way_to_write_it)
            .then(|| part.parse().ok())
            .flatten()
    };
    let numbers: Vec<u32> = text.split('.').map(plain).collect::<Option<_>>()?;
    (2..=3).contains(&numbers.len()).then_some(numbers)
}

/// The version of a milestone: `Raul 0.1`, `Engine 0.2.1`. Any other milestone is not one.
pub fn of_milestone(title: &str) -> Option<Version> {
    let (name, version) = title.trim().split_once(' ')?;
    let (id, ..) = PRODUCTS
        .iter()
        .find(|(id, ..)| name.eq_ignore_ascii_case(id))?;
    Some(Version {
        product: id,
        numbers: numbers(version)?,
    })
}

/// The product and the version of a tag, such as `raul-v0.1.0`.
pub fn of_tag(tag: &str) -> Option<(&'static str, &str)> {
    PRODUCTS
        .iter()
        .find_map(|(id, _, start)| Some((*id, tag.strip_prefix(start)?)))
        .filter(|(_, version)| version.starts_with(|c: char| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_milestone_names_a_product_and_its_version() {
        for (title, label) in [
            ("Raul 0.1", "release:raul-0.1"),
            ("engine 1.20.3", "release:engine-1.20.3"),
            (" RAUL 10.0 ", "release:raul-10.0"),
        ] {
            assert_eq!(of_milestone(title).unwrap().label(), label);
        }
    }

    #[test]
    fn any_other_milestone_is_no_version() {
        for title in [
            "",
            "Raul",
            "Raul 1",
            "Raul  0.1",
            "Raul v0.1",
            "Raul 0.01",
            "Raul 0.1.2.3",
            "Raul 0.1-beta",
            "Raul 0.99999999999",
            "Foundations 0.1",
            "Release Raul 0.1",
        ] {
            assert_eq!(of_milestone(title), None, "{title}");
        }
    }

    #[test]
    fn versions_are_in_the_order_of_their_numbers() {
        let mut all: Vec<Version> = ["Raul 0.10", "Raul 0.9.1", "Raul 0.9"]
            .iter()
            .filter_map(|title| of_milestone(title))
            .collect();
        all.sort();
        let texts: Vec<String> = all.iter().map(Version::text).collect();
        assert_eq!(texts, ["0.9", "0.9.1", "0.10"]);
    }

    #[test]
    fn a_tag_names_a_product_and_its_version() {
        assert_eq!(of_tag("raul-v0.1.0"), Some(("raul", "0.1.0")));
        assert_eq!(
            of_tag("nvengine-v0.2.0-rc.1"),
            Some(("engine", "0.2.0-rc.1"))
        );
        assert_eq!(of_tag("raul-vnext"), None);
        assert_eq!(of_tag("v0.1.0"), None);
    }
}
