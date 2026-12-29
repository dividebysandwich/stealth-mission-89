//! Reading JSBSim's XML elements with their units (FGXMLElement).

use anyhow::{Context, Result, bail};
use glam::DVec3;
use roxmltree::Node;

/// How many of `to` one of `from` is.
fn unit(from: &str, to: &str) -> Result<f64> {
    if from == to {
        return Ok(1.0);
    }
    let m_ft = 3.2808399;
    let factor = |a: &str, b: &str| {
        Some(match (a, b) {
            ("M", "FT") => m_ft,
            ("IN", "FT") => 1.0 / 12.0,
            ("M", "IN") => m_ft * 12.0,
            ("M2", "FT2") => m_ft * m_ft,
            ("KG", "LBS") => 1.0 / 0.45359237,
            ("KG*M2", "SLUG*FT2") => 1.0 / 1.35594,
            ("DEG", "RAD") => 1.0 / (180.0 / std::f64::consts::PI),
            ("N/M", "LBS/FT") | ("N/M/SEC", "LBS/FT/SEC") => 1.0 / 14.5939,
            ("N", "LBS") => 0.22482,
            ("WATTS", "HP") => 0.001341022,
            _ => return None,
        })
    };
    match (factor(from, to), factor(to, from)) {
        (Some(f), _) => Ok(f),
        (_, Some(f)) => Ok(1.0 / f),
        _ => bail!("unknown unit conversion {from} to {to}"),
    }
}

pub(crate) fn child<'a, 'i>(n: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    n.children().find(|c| c.has_tag_name(name))
}

pub(crate) fn children<'a, 'i: 'a>(
    n: Node<'a, 'i>,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'i>> + 'a {
    n.children().filter(move |c| c.has_tag_name(name))
}

pub(crate) fn text<'a>(n: Node<'a, '_>) -> &'a str {
    // (Comments split an element's text into several nodes.)
    let texts = n.children().filter(|t| t.is_text()).filter_map(|t| t.text());
    texts.map(str::trim).find(|t| !t.is_empty()).unwrap_or("")
}

pub(crate) fn parse(s: &str) -> Result<f64> {
    s.trim().parse().with_context(|| format!("not a number: {s:?}"))
}

/// The number in child element `name`, if there is one, in unit `to` (taken as it is without a
/// unit of its own, or with `to` empty).
pub(crate) fn number(n: Node, name: &str, to: &str) -> Result<Option<f64>> {
    let Some(c) = child(n, name) else { return Ok(None) };
    let v = parse(text(c)).with_context(|| format!("<{name}>"))?;
    let f = match c.attribute("unit") {
        Some(u) if !to.is_empty() => unit(u, to)?,
        _ => 1.0,
    };
    Ok(Some(v * f))
}

/// The x, y, z (or roll, pitch, yaw) of an element, in unit `to`; those missing are 0.
pub(crate) fn triplet(n: Node, to: &str) -> Result<DVec3> {
    let f = n.attribute("unit").map_or(Ok(1.0), |u| unit(u, to))?;
    let at = |a: &str, b: &str| -> Result<f64> {
        Ok(number(n, a, "")?.or(number(n, b, "")?).unwrap_or(0.0) * f)
    };
    Ok(DVec3::new(at("x", "roll")?, at("y", "pitch")?, at("z", "yaw")?))
}

/// The `<location>` called `name`, in inches.
pub(crate) fn location(n: Node, name: Option<&str>) -> Result<Option<DVec3>> {
    children(n, "location")
        .find(|l| name.is_none() || l.attribute("name") == name)
        .map(|l| triplet(l, "IN"))
        .transpose()
}
