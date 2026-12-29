//! Lookup tables (FGTable): linear between their breakpoints, held at their ends.

use anyhow::{Context, Result, bail, ensure};
use roxmltree::Node;

use crate::props::Names;
use crate::xml::{children, parse, text};

/// A property read by a table or a function: its slot, and whether negated (`-name`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Var {
    pub slot: usize,
    pub sign: f64,
}

impl Var {
    pub fn read(names: &mut Names, name: &str) -> Self {
        let name = name.trim();
        match name.strip_prefix('-') {
            Some(n) => Self { slot: names.slot(n), sign: -1.0 },
            None => Self { slot: names.slot(name), sign: 1.0 },
        }
    }

    pub fn get(&self, p: &[f64]) -> f64 {
        p[self.slot] * self.sign
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Table {
    One {
        row: Var,
        x: Vec<f64>,
        y: Vec<f64>,
    },
    /// `z` row by row.
    Two {
        row: Var,
        col: Var,
        x: Vec<f64>,
        c: Vec<f64>,
        z: Vec<f64>,
    },
    /// Tables between the breakpoints of a third property.
    Three {
        key: Var,
        at: Vec<f64>,
        tables: Vec<Table>,
    },
}

/// The interval `v` is in (its lower breakpoint) and how far along it, held at the ends.
fn locate(xs: &[f64], v: f64) -> (usize, f64) {
    if xs.len() < 2 || v <= xs[0] || v.is_nan() {
        return (0, 0.0);
    }
    let n = xs.len();
    if v >= xs[n - 1] {
        return (n - 2, 1.0);
    }
    let i = xs.partition_point(|&x| x < v).max(1) - 1;
    (i, (v - xs[i]) / (xs[i + 1] - xs[i]))
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Row by row values `z` at rows `x` and columns `c`.
fn two(x: &[f64], c: &[f64], z: &[f64], row: f64, column: f64) -> f64 {
    let (i, t) = locate(x, row);
    let (j, u) = locate(c, column);
    let w = c.len();
    let (i1, j1) = ((i + 1).min(x.len() - 1), (j + 1).min(w - 1));
    let at = |i: usize| lerp(z[i * w + j], z[i * w + j1], u);
    lerp(at(i), at(i1), t)
}

fn increasing(xs: &[f64]) -> Result<()> {
    ensure!(xs.windows(2).all(|w| w[1] > w[0]), "table breakpoints not increasing: {xs:?}");
    Ok(())
}

fn numbers(s: &str) -> Result<Vec<f64>> {
    s.split_whitespace().map(parse).collect()
}

impl Table {
    /// A table without variables, looked up with [`Table::at`]: by row alone or with a column.
    pub fn read_plain(n: Node) -> Result<Self> {
        let data = children(n, "tableData").next().context("table without data")?;
        let none = Var { slot: 0, sign: 1.0 };
        let mut lines = text(data).lines().filter(|l| !l.trim().is_empty());
        let c = numbers(lines.next().context("empty table")?)?;
        increasing(&c)?;
        let (mut x, mut z) = (Vec::new(), Vec::new());
        for l in lines {
            let r = numbers(l)?;
            ensure!(r.len() == c.len() + 1, "table row {l:?} against {} columns", c.len());
            x.push(r[0]);
            z.extend_from_slice(&r[1..]);
        }
        increasing(&x)?;
        ensure!(!x.is_empty(), "empty table");
        Ok(Table::Two { row: none, col: none, x, c, z })
    }

    /// The value at a row and column.
    pub fn at(&self, row: f64, column: f64) -> f64 {
        let Table::Two { x, c, z, .. } = self else { return 0.0 };
        two(x, c, z, row, column)
    }

    pub fn read(n: Node, names: &mut Names) -> Result<Self> {
        let var = |names: &mut Names, lookup: &str| {
            children(n, "independentVar")
                .find(|v| v.attribute("lookup") == Some(lookup))
                .map(|v| Var::read(names, text(v)))
        };
        let row = var(names, "row").or_else(|| {
            children(n, "independentVar")
                .find(|v| v.attribute("lookup").is_none())
                .map(|v| Var::read(names, text(v)))
        });
        let row = row.context("table without a row variable")?;
        let col = var(names, "column");
        let key = var(names, "table");
        let one = |data: &str| -> Result<Table> {
            let Some(col) = col else {
                let d = numbers(data)?;
                ensure!(!d.is_empty() && d.len() % 2 == 0, "odd table data");
                let x: Vec<f64> = d.iter().step_by(2).copied().collect();
                increasing(&x)?;
                return Ok(Table::One {
                    row,
                    x,
                    y: d.iter().skip(1).step_by(2).copied().collect(),
                });
            };
            let mut lines = data.lines().filter(|l| !l.trim().is_empty());
            let c = numbers(lines.next().context("empty table")?)?;
            increasing(&c)?;
            let (mut x, mut z) = (Vec::new(), Vec::new());
            for l in lines {
                let r = numbers(l)?;
                ensure!(r.len() == c.len() + 1, "table row {l:?} against {} columns", c.len());
                x.push(r[0]);
                z.extend_from_slice(&r[1..]);
            }
            increasing(&x)?;
            Ok(Table::Two { row, col, x, c, z })
        };
        // (A comment splits an element's text into several nodes.)
        let data = |d: Node| -> String {
            d.children().filter(|t| t.is_text()).filter_map(|t| t.text()).collect()
        };
        let blocks: Vec<Node> = children(n, "tableData").collect();
        match (key, blocks.as_slice()) {
            (None, [d]) => one(&data(*d)),
            (Some(key), many) if !many.is_empty() => {
                let mut at = Vec::new();
                let mut tables = Vec::new();
                for d in many {
                    at.push(parse(d.attribute("breakPoint").context("no breakPoint")?)?);
                    tables.push(one(&data(*d))?);
                }
                increasing(&at)?;
                Ok(Table::Three { key, at, tables })
            }
            _ => bail!("table with {} data blocks", blocks.len()),
        }
    }

    pub fn get(&self, p: &[f64]) -> f64 {
        match self {
            Table::One { row, x, y } => {
                let (i, t) = locate(x, row.get(p));
                if x.len() < 2 { y[0] } else { lerp(y[i], y[i + 1], t) }
            }
            Table::Two { row, col, x, c, z } => two(x, c, z, row.get(p), col.get(p)),
            Table::Three { key, at, tables } => {
                let (i, t) = locate(at, key.get(p));
                let a = tables[i].get(p);
                if t == 0.0 { a } else { lerp(a, tables[i + 1].get(p), t) }
            }
        }
    }
}
