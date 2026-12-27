use crate::error::FracError;

const fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }

    a.abs()
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Frac {
    num: i128,
    den: i128,
}

impl Frac {
    pub fn new(num: i128, den: i128) -> Result<Self, FracError> {
        if den == 0 {
            return Err(FracError::DivisionByZero);
        }

        if num == i128::MIN || den == i128::MAX {
            return Err(FracError::Overflow);
        }

        let mut frac = Self { num, den };
        frac.simplify_frac();
        Ok(frac)
    }

    fn simplify_frac(&mut self) {
        let gcd = gcd(self.num, self.den);

        self.num /= gcd;
        self.den /= gcd;
    }
}

impl std::ops::Neg for Frac {
    type Output = Frac;

    fn neg(self) -> Self::Output {
        todo!()
    }
}
