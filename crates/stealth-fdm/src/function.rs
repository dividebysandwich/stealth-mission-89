//! The functions an aircraft file builds its coefficients of (FGFunction).

use anyhow::{Context, Result, bail, ensure};
use roxmltree::Node;

use crate::props::Names;
use crate::table::{Table, Var};
use crate::xml::{parse, text};

#[derive(Debug, Clone)]
pub(crate) enum Expr {
    Value(f64),
    Property(Var),
    Table(Box<Table>),
    Op(Op, Vec<Expr>),
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Op {
    Product,
    Sum,
    Difference,
    Quotient,
    Pow,
    Sqrt,
    Exp,
    Ln,
    Abs,
    Sign,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Atan2,
    Min,
    Max,
    Avg,
    ToRadians,
    ToDegrees,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Nq,
    And,
    Or,
    Not,
    IfThen,
    Mod,
}

impl Expr {
    pub fn read(n: Node, names: &mut Names) -> Result<Self> {
        let name = n.tag_name().name();
        let op = match name {
            "value" | "v" => return Ok(Expr::Value(parse(text(n))?)),
            "property" | "p" => return Ok(Expr::Property(Var::read(names, text(n)))),
            "table" | "t" => return Ok(Expr::Table(Box::new(Table::read(n, names)?))),
            "pi" => return Ok(Expr::Value(std::f64::consts::PI)),
            "function" => return Self::body(n, names),
            "product" => Op::Product,
            "sum" => Op::Sum,
            "difference" => Op::Difference,
            "quotient" => Op::Quotient,
            "pow" => Op::Pow,
            "sqrt" => Op::Sqrt,
            "exp" => Op::Exp,
            "ln" => Op::Ln,
            "abs" => Op::Abs,
            "sign" => Op::Sign,
            "sin" => Op::Sin,
            "cos" => Op::Cos,
            "tan" => Op::Tan,
            "asin" => Op::Asin,
            "acos" => Op::Acos,
            "atan" => Op::Atan,
            "atan2" => Op::Atan2,
            "min" => Op::Min,
            "max" => Op::Max,
            "avg" => Op::Avg,
            "toradians" => Op::ToRadians,
            "todegrees" => Op::ToDegrees,
            "lt" => Op::Lt,
            "le" => Op::Le,
            "gt" => Op::Gt,
            "ge" => Op::Ge,
            "eq" => Op::Eq,
            "nq" => Op::Nq,
            "and" => Op::And,
            "or" => Op::Or,
            "not" => Op::Not,
            "ifthen" => Op::IfThen,
            "fmod" | "mod" => Op::Mod,
            _ => bail!("unknown function element <{name}>"),
        };
        let args = args(n, names)?;
        let (lo, hi) = match op {
            Op::Product | Op::Sum | Op::Min | Op::Max | Op::Avg | Op::And | Op::Or => {
                (1, usize::MAX)
            }
            Op::Difference => (1, usize::MAX),
            Op::IfThen => (3, 3),
            Op::Quotient
            | Op::Pow
            | Op::Atan2
            | Op::Lt
            | Op::Le
            | Op::Gt
            | Op::Ge
            | Op::Eq
            | Op::Nq
            | Op::Mod => (2, 2),
            _ => (1, 1),
        };
        ensure!((lo..=hi).contains(&args.len()), "<{name}> with {} arguments", args.len());
        Ok(Expr::Op(op, args))
    }

    /// The single value inside a `<function>`.
    fn body(n: Node, names: &mut Names) -> Result<Self> {
        let mut a = args(n, names)?;
        ensure!(a.len() == 1, "function with {} values", a.len());
        Ok(a.remove(0))
    }

    pub fn get(&self, p: &[f64]) -> f64 {
        let (op, a) = match self {
            Expr::Value(v) => return *v,
            Expr::Property(v) => return v.get(p),
            Expr::Table(t) => return t.get(p),
            Expr::Op(op, a) => (op, a),
        };
        let v = |i: usize| a[i].get(p);
        let all = || a.iter().map(|e| e.get(p));
        let is = |b: bool| b as u8 as f64;
        match op {
            Op::Product => {
                let mut r = 1.0;
                for e in a {
                    r *= e.get(p);
                }
                r
            }
            Op::Sum => all().sum(),
            Op::Difference => v(0) - all().skip(1).sum::<f64>(),
            Op::Quotient => {
                let d = v(1);
                if d != 0.0 { v(0) / d } else { f64::MAX }
            }
            Op::Pow => v(0).powf(v(1)),
            Op::Sqrt => v(0).max(0.0).sqrt(),
            Op::Exp => v(0).exp(),
            Op::Ln => v(0).ln(),
            Op::Abs => v(0).abs(),
            Op::Sign => {
                if v(0) < 0.0 {
                    -1.0
                } else {
                    1.0
                }
            }
            Op::Sin => v(0).sin(),
            Op::Cos => v(0).cos(),
            Op::Tan => v(0).tan(),
            Op::Asin => v(0).clamp(-1.0, 1.0).asin(),
            Op::Acos => v(0).clamp(-1.0, 1.0).acos(),
            Op::Atan => v(0).atan(),
            Op::Atan2 => v(0).atan2(v(1)),
            Op::Min => all().fold(f64::MAX, f64::min),
            Op::Max => all().fold(f64::MIN, f64::max),
            Op::Avg => all().sum::<f64>() / a.len() as f64,
            Op::ToRadians => v(0).to_radians(),
            Op::ToDegrees => v(0).to_degrees(),
            Op::Lt => is(v(0) < v(1)),
            Op::Le => is(v(0) <= v(1)),
            Op::Gt => is(v(0) > v(1)),
            Op::Ge => is(v(0) >= v(1)),
            Op::Eq => is(v(0) == v(1)),
            Op::Nq => is(v(0) != v(1)),
            Op::And => is(all().all(|x| x != 0.0)),
            Op::Or => is(all().any(|x| x != 0.0)),
            Op::Not => is(v(0) == 0.0),
            Op::IfThen => {
                if v(0) != 0.0 {
                    v(1)
                } else {
                    v(2)
                }
            }
            Op::Mod => v(0) % v(1),
        }
    }
}

fn args(n: Node, names: &mut Names) -> Result<Vec<Expr>> {
    n.children()
        .filter(|c| c.is_element() && !c.has_tag_name("description"))
        .map(|c| Expr::read(c, names))
        .collect()
}

/// A named function: its value goes to the property of its name, where others read it.
#[derive(Debug, Clone)]
pub(crate) struct Function {
    slot: Option<usize>,
    expr: Expr,
}

impl Function {
    pub fn read(n: Node, names: &mut Names) -> Result<Self> {
        let name = n.attribute("name");
        let expr = Expr::read(n, names).with_context(|| format!("function {name:?}"))?;
        Ok(Self { slot: name.map(|s| names.slot(s)), expr })
    }

    /// The same without its property.
    pub fn unnamed(self) -> Self {
        Self { slot: None, ..self }
    }

    pub fn run(&self, p: &mut [f64]) -> f64 {
        let v = self.expr.get(p);
        if let Some(s) = self.slot {
            p[s] = v;
        }
        v
    }
}
