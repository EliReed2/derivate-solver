//! Exact fractions, always in lowest terms with the sign on top. Every sum
//! and product is checked: one that does not fit in 64 bits is `None`, and
//! the solver refuses the problem rather than show a wrapped number.
//! Ported from Linear equation's `fraction.rs`.

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fraction {
    num: i64,
    den: i64,
}

pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    i64::try_from(a).unwrap_or(1)
}

fn narrow(num: i128, den: i128) -> Option<Fraction> {
    if den == 0 {
        return None;
    }
    let (mut a, mut b) = (num.unsigned_abs(), den.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    let g = i128::try_from(a).ok()? * den.signum();
    Some(Fraction {
        num: i64::try_from(num / g).ok()?,
        den: i64::try_from(den / g).ok()?,
    })
}

impl Fraction {
    pub const ZERO: Fraction = Fraction { num: 0, den: 1 };
    pub const ONE: Fraction = Fraction { num: 1, den: 1 };

    /// `None` when `den` is zero.
    pub fn new(num: i64, den: i64) -> Option<Fraction> {
        narrow(i128::from(num), i128::from(den))
    }

    pub fn whole(n: i64) -> Fraction {
        Fraction { num: n, den: 1 }
    }

    pub fn num(self) -> i64 {
        self.num
    }

    pub fn den(self) -> i64 {
        self.den
    }

    pub fn is_whole(self) -> bool {
        self.den == 1
    }

    pub fn is_negative(self) -> bool {
        self.num < 0
    }

    pub fn abs(self) -> Fraction {
        if self.num < 0 {
            self.negated()
        } else {
            self
        }
    }

    pub fn negated(self) -> Fraction {
        Fraction {
            num: self.num.saturating_neg(),
            den: self.den,
        }
    }

    pub fn plus(self, o: Fraction) -> Option<Fraction> {
        let (a, b) = (i128::from(self.num), i128::from(self.den));
        let (c, d) = (i128::from(o.num), i128::from(o.den));
        narrow((a * d).checked_add(c * b)?, b * d)
    }

    pub fn minus(self, o: Fraction) -> Option<Fraction> {
        self.plus(o.negated())
    }

    pub fn times(self, o: Fraction) -> Option<Fraction> {
        narrow(
            i128::from(self.num) * i128::from(o.num),
            i128::from(self.den) * i128::from(o.den),
        )
    }

    pub fn over(self, o: Fraction) -> Option<Fraction> {
        narrow(
            i128::from(self.num) * i128::from(o.den),
            i128::from(self.den) * i128::from(o.num),
        )
    }

    /// A whole-number power. `None` for zero to a negative power.
    pub fn power(self, n: i64) -> Option<Fraction> {
        let mut out = Fraction::ONE;
        for _ in 0..n.unsigned_abs() {
            out = out.times(self)?;
        }
        if n < 0 {
            Fraction::ONE.over(out)
        } else {
            Some(out)
        }
    }

    pub fn compare(self, o: Fraction) -> Ordering {
        (i128::from(self.num) * i128::from(o.den)).cmp(&(i128::from(o.num) * i128::from(self.den)))
    }

    /// "−8/3", "5": a true minus sign in front, no bottom number of 1.
    pub fn text(self) -> String {
        let sign = if self.num < 0 { "−" } else { "" };
        let top = self.num.unsigned_abs();
        match self.den {
            1 => format!("{sign}{top}"),
            d => format!("{sign}{top}/{d}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(a: i64, b: i64) -> Fraction {
        Fraction::new(a, b).unwrap()
    }

    #[test]
    fn minus_eight_over_three_keeps_its_sign_in_front() {
        assert_eq!(f(-8, 3).text(), "−8/3");
        assert_eq!(f(8, -3).text(), "−8/3");
        assert_eq!(f(-8, -3).text(), "8/3");
    }

    #[test]
    fn six_over_four_is_three_over_two() {
        assert_eq!(f(6, 4).text(), "3/2");
        assert_eq!(f(0, -7).text(), "0");
    }

    #[test]
    fn sums_products_and_powers_are_exact() {
        // 1/2 + 1/3 = 5/6; 3 · −8/3 = −8; (2/3)^−2 = 9/4
        assert_eq!(f(1, 2).plus(f(1, 3)).unwrap().text(), "5/6");
        assert_eq!(f(3, 1).times(f(-8, 3)).unwrap().text(), "−8");
        assert_eq!(f(2, 3).power(-2).unwrap().text(), "9/4");
    }

    #[test]
    fn an_overflow_is_refused() {
        let big = Fraction::whole(i64::MAX);
        assert_eq!(big.plus(Fraction::ONE), None);
        assert_eq!(big.times(big), None);
        assert_eq!(Fraction::whole(999).power(20), None);
    }

    #[test]
    fn dividing_by_zero_has_no_value() {
        assert_eq!(Fraction::new(1, 0), None);
        assert_eq!(Fraction::ONE.over(Fraction::ZERO), None);
        assert_eq!(Fraction::ZERO.power(-1), None);
    }
}
