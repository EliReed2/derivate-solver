//! Approximate numbers for the graph and the slope check, built from whole
//! numbers so that the core holds no floats (D2). A value is `m · 2^e` with
//! `m` of 62 bits, about 18 digits. Nothing here ever enters a step (DE-1).

use std::cmp::Ordering;

use crate::fraction::Fraction;

const BITS: i64 = 62;
/// Values outside about 2^(±2^30) count as having none.
const REACH: i64 = 1 << 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Num {
    m: i64,
    e: i64,
}

/// π · 2^125 and ln 2 · 2^128, the first 128 bits of each.
const PI_BITS: u128 = 0x6487_ED51_10B4_611A_6263_3145_C06E_0E68;
const LN2_BITS: u128 = 0xB172_17F7_D1CF_79AB_C9E3_B398_03F2_F6AF;

fn make(m: i128, e: i64) -> Num {
    if m == 0 {
        return Num { m: 0, e: 0 };
    }
    let have = 128 - i64::from(m.unsigned_abs().leading_zeros());
    let shift = have - BITS;
    let (m, e) = if shift > 0 {
        ((m + (1i128 << (shift - 1))) >> shift, e + shift)
    } else {
        (m << -shift, e + shift)
    };
    // rounding up can carry into one more bit
    if m.unsigned_abs() >> BITS != 0 {
        return Num {
            m: (m >> 1) as i64,
            e: e + 1,
        };
    }
    Num { m: m as i64, e }
}

fn isqrt(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x = 1u128 << ((129 - n.leading_zeros()) / 2);
    loop {
        let y = (x + n / x) >> 1;
        if y >= x {
            return x;
        }
        x = y;
    }
}

impl Num {
    pub const ZERO: Num = Num { m: 0, e: 0 };

    pub fn whole(n: i64) -> Num {
        make(i128::from(n), 0)
    }

    pub fn ratio(a: i64, b: i64) -> Num {
        Num::whole(a).over(Num::whole(b)).unwrap_or(Num::ZERO)
    }

    pub fn of(f: Fraction) -> Num {
        Num::ratio(f.num(), f.den())
    }

    /// 2 to a whole power.
    pub fn two_to(e: i64) -> Num {
        make(1, e)
    }

    pub fn pi() -> Num {
        make((PI_BITS >> 1) as i128, -124)
    }

    pub fn is_zero(self) -> bool {
        self.m == 0
    }

    pub fn is_negative(self) -> bool {
        self.m < 0
    }

    /// Too large or too small to carry on with.
    pub fn in_reach(self) -> bool {
        self.e.abs() < REACH
    }

    pub fn opposite(self) -> Num {
        Num {
            m: -self.m,
            e: self.e,
        }
    }

    pub fn abs(self) -> Num {
        Num {
            m: self.m.abs(),
            e: self.e,
        }
    }

    pub fn plus(self, o: Num) -> Num {
        if self.m == 0 {
            return o;
        }
        if o.m == 0 {
            return self;
        }
        let (big, small) = if self.e >= o.e { (self, o) } else { (o, self) };
        let gap = big.e - small.e;
        if gap > BITS {
            return big;
        }
        make((i128::from(big.m) << gap) + i128::from(small.m), small.e)
    }

    pub fn minus(self, o: Num) -> Num {
        self.plus(o.opposite())
    }

    pub fn times(self, o: Num) -> Num {
        make(i128::from(self.m) * i128::from(o.m), self.e + o.e)
    }

    pub fn over(self, o: Num) -> Option<Num> {
        if o.m == 0 {
            return None;
        }
        Some(make(
            (i128::from(self.m) << 64) / i128::from(o.m),
            self.e - o.e - 64,
        ))
    }

    pub fn compare(self, o: Num) -> Ordering {
        self.minus(o).m.cmp(&0)
    }

    pub fn less(self, o: Num) -> bool {
        self.compare(o) == Ordering::Less
    }

    pub fn min(self, o: Num) -> Num {
        if o.less(self) {
            o
        } else {
            self
        }
    }

    pub fn max(self, o: Num) -> Num {
        if self.less(o) {
            o
        } else {
            self
        }
    }

    pub fn half(self) -> Num {
        self.times(Num::two_to(-1))
    }

    /// The nearest whole number, or `None` when it is too large to hold.
    pub fn round(self) -> Option<i64> {
        self.plus(Num::ratio(1, 2)).floor()
    }

    pub fn floor(self) -> Option<i64> {
        if self.e > 0 {
            return None;
        }
        if self.e <= -64 {
            return Some(if self.m < 0 { -1 } else { 0 });
        }
        Some(self.m >> (-self.e).min(63))
    }

    /// The value in steps of 2^-`bits`, for a remainder that keeps its digits.
    fn fixed(self, bits: i64) -> i128 {
        let shift = self.e + bits;
        match shift {
            s if s >= 0 => i128::from(self.m) << s.min(64),
            s if s > -64 => i128::from(self.m) >> -s,
            _ => 0,
        }
    }

    pub fn sqrt(self) -> Option<Num> {
        if self.m < 0 {
            return None;
        }
        if self.m == 0 {
            return Some(self);
        }
        let odd = self.e.rem_euclid(2);
        let n = (self.m as u128) << (62 + odd);
        Some(make(isqrt(n) as i128, (self.e - odd - 62) / 2))
    }

    pub fn exp(self) -> Option<Num> {
        if self.m == 0 {
            return Some(Num::whole(1));
        }
        if self.e + BITS > 30 {
            // e to a huge negative power is as good as zero
            return if self.m < 0 { Some(Num::ZERO) } else { None };
        }
        let ln2 = (LN2_BITS >> 38) as i128;
        let x = self.fixed(90);
        let k = (x + ln2 / 2).div_euclid(ln2);
        let r = make(x - k * ln2, -90);
        let mut sum = Num::whole(1);
        let mut term = Num::whole(1);
        for n in 1..=20 {
            term = term.times(r).over(Num::whole(n))?;
            sum = sum.plus(term);
        }
        Some(Num {
            m: sum.m,
            e: sum.e + k as i64,
        })
        .filter(|v| v.in_reach())
    }

    pub fn ln(self) -> Option<Num> {
        if self.m <= 0 {
            return None;
        }
        // self = y · 2^k with y between 1/√2 and √2
        let mut y = Num {
            m: self.m,
            e: 1 - BITS,
        };
        let mut k = self.e + BITS - 1;
        if Num::ratio(7, 5).less(y) {
            y = y.half();
            k += 1;
        }
        let one = Num::whole(1);
        let t = y.minus(one).over(y.plus(one))?;
        let square = t.times(t);
        let (mut sum, mut power) = (Num::ZERO, t);
        for n in 0..16 {
            sum = sum.plus(power.over(Num::whole(2 * n + 1))?);
            power = power.times(square);
        }
        let ln2 = make((LN2_BITS >> 2) as i128, -126);
        Some(sum.plus(sum).plus(ln2.times(Num::whole(k))))
    }

    /// (sin, cos). `None` when the angle is too large to say which.
    pub fn sin_cos(self) -> Option<(Num, Num)> {
        if self.m != 0 && self.e + BITS > 30 {
            return None;
        }
        let quarter = (PI_BITS >> 46) as i128; // π/2 in steps of 2^-80
        let x = self.fixed(80);
        let k = (x + quarter / 2).div_euclid(quarter);
        // a small angle keeps all its digits
        let r = if k == 0 { self } else { make(x - k * quarter, -80) };
        let square = r.times(r).opposite();
        let series = |first: Num, from: i64| -> Option<Num> {
            let (mut sum, mut term) = (first, first);
            for n in 0..12 {
                let a = from + 2 * n;
                term = term.times(square).over(Num::whole(a * (a + 1)))?;
                sum = sum.plus(term);
            }
            Some(sum)
        };
        let s = series(r, 2)?;
        let c = series(Num::whole(1), 1)?;
        Some(match k.rem_euclid(4) {
            0 => (s, c),
            1 => (c, s.opposite()),
            2 => (s.opposite(), c.opposite()),
            _ => (c.opposite(), s),
        })
    }

    /// Rounded to `places` decimals, with no trailing zeros: "0.25", "24".
    /// A value too long to write out is given as a power of ten.
    pub fn text(self, places: u32) -> String {
        let scale = 10i64.pow(places);
        let sign = if self.m < 0 { "−" } else { "" };
        let Some(n) = self
            .abs()
            .times(Num::whole(scale))
            .round()
            .filter(|n| *n < 1_000_000 * scale)
        else {
            let ten = Num::whole(10);
            let (mut v, mut power) = (self.abs(), 0);
            let digits = Num::whole(10).ln().and_then(|t| self.abs().ln()?.over(t));
            if let Some(d) = digits.and_then(Num::floor) {
                power = d;
                v = Num::whole(d)
                    .times(ten.ln().unwrap_or(ten))
                    .exp()
                    .and_then(|p| self.abs().over(p))
                    .unwrap_or(v);
            }
            return format!("{sign}{} · 10^{power}", v.text(2));
        };
        if n == 0 {
            return "0".into();
        }
        let (whole, rest) = (n / scale, n % scale);
        let tail = format!("{rest:0width$}", width = places as usize);
        let tail = tail.trim_end_matches('0');
        if rest == 0 {
            format!("{sign}{whole}")
        } else {
            format!("{sign}{whole}.{tail}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_values_match_a_printed_table() {
        // from a printed table of constants, to 12 decimals
        let one = Num::whole(1);
        let (s, c) = one.sin_cos().unwrap();
        for (value, table) in [
            (one.exp().unwrap(), "2.718281828459"),
            (Num::whole(2).ln().unwrap(), "0.69314718056"),
            (s, "0.841470984808"),
            (c, "0.540302305868"),
            (Num::whole(2).sqrt().unwrap(), "1.414213562373"),
            (Num::pi(), "3.14159265359"),
        ] {
            assert_eq!(value.text(12), table);
        }
    }

    #[test]
    fn exp_and_ln_undo_each_other_far_from_one() {
        for n in [-40, -7, 3, 25, 300] {
            let back = Num::whole(n).exp().unwrap().ln().unwrap();
            assert_eq!(back.text(10), Num::whole(n).text(10));
        }
    }

    #[test]
    fn sine_keeps_its_place_after_many_turns() {
        // sin(1000) = 0.826879540532, from a printed table
        let (s, _) = Num::whole(1000).sin_cos().unwrap();
        assert_eq!(s.text(9), "0.826879541");
    }

    #[test]
    fn what_has_no_value_says_so() {
        assert_eq!(Num::ZERO.ln(), None);
        assert_eq!(Num::whole(-1).sqrt(), None);
        assert_eq!(Num::whole(1).over(Num::ZERO), None);
        assert_eq!(Num::two_to(40).exp(), None);
    }

    #[test]
    fn decimals_are_rounded_and_trimmed() {
        assert_eq!(Num::ratio(1, 4).text(3), "0.25");
        assert_eq!(Num::ratio(-2, 3).text(3), "−0.667");
        assert_eq!(Num::ratio(-1, 9999).text(3), "0");
        assert_eq!(Num::whole(25_000_000).text(3), "2.5 · 10^7");
    }
}
