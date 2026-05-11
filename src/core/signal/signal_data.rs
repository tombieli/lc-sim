use std::fmt::{Debug, Display, Formatter};
use std::iter;

/// Trait describing bounds required for types used in [signals](super::Signal).
///
/// Signal data needs to be [cloned](Clone::clone) to copy state between [`next`](super::ReadableSignal::next)
/// and [`current`](super::ReadableSignal::current). [`PartialEq`] is required to examine if state were
/// really changed and set [`changed`](super::ReadableSignal::changed) flag.
///
/// Functions and a constant defined in trait are used for debug purposes mainly by [`IntrospectionListener`](super::super::IntrospectionListener).
pub trait SignalData: Clone + PartialEq {

    /// Size of data type in bits.
    const WIDTH: usize;

    /// Returns bits number `index`. If `index` is out of scope it returns [`None`](None).
    fn get_bit(&self, index: usize) -> Option<bool>;

    /// Returns optional description as something which can displayed as text. See [`Display`].
    fn description(&self) -> Option<impl Display> ;

    /// Returns iterator which iterates over bits in order from 0 to [`Self::WIDTH`] - 1.
    fn bit_iter(&self) -> impl Iterator<Item = bool> {
        (0..Self::WIDTH).filter_map(|i| self.get_bit(i))
    }
}

/// Utility struct which implements [`Display`] trait and does absolutely nothing. Used as stub.
pub struct DisplayUnit;

impl Display for DisplayUnit {
    fn fmt(&self, _: &mut Formatter<'_>) -> std::fmt::Result {
        Ok(())
    }
}

/// Wrapper struct which implements [`Display`] trait using [`Debug`] trait.
pub struct DisplayDebug<'a, T: Debug>(&'a T);

impl<'a, T: Debug> Display for DisplayDebug<'a, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl<'a, T: Debug> From<&'a T> for DisplayDebug<'a, T> {
    fn from(value: &'a T) -> Self {
        Self(value)
    }
}

impl SignalData for bool {
    const WIDTH: usize = 1;

    fn get_bit(&self, index: usize) -> Option<bool> {
        if index == 0 { Some(*self) } else { None }
    }

    fn description(&self) -> Option<impl Display>  {
        Option::<DisplayUnit>::None
    }
}

macro_rules! impl_for_integer {
    ($t:ty, $s: expr) => {
        impl SignalData for $t {
            const WIDTH: usize = $s as usize;
            fn get_bit(&self, index: usize) -> Option<bool> {
                if index < Self::WIDTH {
                    Some(*self & (1 << index) != 0)
                } else {
                    None
                }
            }

            fn description(&self) -> Option<impl Display> {
                Option::<DisplayUnit>::None
            }
        }
    };
}

impl_for_integer!(i8, 8);
impl_for_integer!(i16, 16);
impl_for_integer!(i32, 32);
impl_for_integer!(i64, 64);
impl_for_integer!(isize, isize::BITS);
impl_for_integer!(u8, 8);
impl_for_integer!(u16, 16);
impl_for_integer!(u32, 32);
impl_for_integer!(u64, 64);
impl_for_integer!(usize, usize::BITS);

macro_rules! impl_for_tuple {
    ( ($($hn:ident : $h:ident),*), $t:ident ) => {
        impl<$($h: SignalData),* , $t: SignalData > SignalData for ($($h),* , $t)  {
            const WIDTH: usize = $($h::WIDTH + )* $t::WIDTH;
            fn get_bit(&self, index: usize) -> Option<bool> {
                let base = Self::WIDTH - $t::WIDTH;
                if index < Self::WIDTH {
                    if index >= base {
                        let (.., d) = &self;
                        d.get_bit(index - base)
                    } else {
                        let ($($hn),* , _) = &self;
                        ($($hn),*).get_bit(index)
                    }
                } else {
                    None
                }
            }

            fn description(&self) -> Option<impl Display> {
                let ($($hn),* , d) = &self;
                let mut res = String::new();
                $(
                    res.push_str(&$hn.description().map(|e| e.to_string()).unwrap_or(String::default()));
                )*
                res.push_str(&d.description().map(|e| e.to_string()).unwrap_or(String::default()));

                Some(res)
            }

            fn bit_iter(&self) -> impl Iterator<Item = bool> {
                let ($($hn),* , d) = &self;
                let it = iter::empty();
                $(
                    let it = it.chain($hn.bit_iter());
                )*
                it.chain(d.bit_iter())
            }
        }
    };
}

impl<T: SignalData> SignalData for &T {
    const WIDTH: usize = T::WIDTH;

    fn get_bit(&self, index: usize) -> Option<bool> {
        (*self).get_bit(index)
    }

    fn description(&self) -> Option<impl Display> {
        (*self).description()
    }
}

impl SignalData for () {
    const WIDTH: usize = 0;

    fn get_bit(&self, _: usize) -> Option<bool> {
        None
    }

    fn description(&self) -> Option<impl Display> {
        Option::<DisplayUnit>::None
    }
}

impl_for_tuple! {(t1: T1), E}
impl_for_tuple! {(t1: T1, t2: T2), E}
impl_for_tuple! {(t1: T1, t2: T2, t3: T3), E}
impl_for_tuple! {(t1: T1, t2: T2, t3: T3, t4: T4), E}
impl_for_tuple! {(t1: T1, t2: T2, t3: T3, t4: T4, t5: T5), E}
impl_for_tuple! {(t1: T1, t2: T2, t3: T3, t4: T4, t5: T5, t6: T6), E}
impl_for_tuple! {(t1: T1, t2: T2, t3: T3, t4: T4, t5: T5, t6: T6, t7: T7), E}
impl_for_tuple! {(t1: T1, t2: T2, t3: T3, t4: T4, t5: T5, t6: T6, t7: T7, t8: T8), E}
impl_for_tuple! {(t1: T1, t2: T2, t3: T3, t4: T4, t5: T5, t6: T6, t7: T7, t8: T8, t9: T9), E}

/// Wrapper struct for displaying limited number of bits.
///
/// For instance if we want to display only two youngest bits from u8 we can do:
///
/// ```rust
/// use lc_sim::core::*;
///
/// let masked = Masked::<_, 2, 0>(5u8);
/// let bits: Vec<bool> = masked.bit_iter().collect();
///
/// assert_eq!(bits, [true, false]); // Testing for bits 01.
/// ```
///
/// However, we can choose some bits in the middle:
/// ```rust
/// use lc_sim::core::*;
///
/// let masked = Masked::<_, 2, 1>(5u8);
/// let bits: Vec<bool> = masked.bit_iter().collect();
///
/// assert_eq!(bits, [false, true]); // Testing for bits 10.
/// ```
#[derive(Default, Clone, PartialEq)]
pub struct Masked<T: SignalData, const N: usize, const OFF: usize = 0> (pub T);

impl<T: SignalData, const N: usize, const OFF: usize> Masked<T, N, OFF> {
    const OK: () = assert!(T::WIDTH >= OFF + N);
}

impl<T: SignalData, const N: usize, const OFF: usize> From<T> for Masked<T, N, OFF> {
    fn from(value: T) -> Self {
        let () = Self::OK;
        Self(value)
    }
}

impl<T: SignalData, const N: usize, const OFF: usize> SignalData for Masked<T, N, OFF> {
    const WIDTH: usize = N;

    fn get_bit(&self, index: usize) -> Option<bool> {
        if index < Self::WIDTH {
            self.0.get_bit(index + OFF)
        } else {
            None
        }
    }

    fn description(&self) -> Option<impl Display> {
        self.0.description()
    }
}

impl<T: SignalData> SignalData for Option<T> {
    const WIDTH: usize = 1 + T::WIDTH;

    fn get_bit(&self, index: usize) -> Option<bool> {
        match (self, index) {
            (None, idx) if idx < Self::WIDTH => Some(false),
            (Some(_), idx) if idx == Self::WIDTH - 1 => Some(true),
            (Some(t), idx) if idx < Self::WIDTH - 1 => t.get_bit(idx),
            _ => None,
        }
    }

    fn description(&self) -> Option<impl Display> {
        self.as_ref().and_then(|t| t.description())
    }
}

#[cfg(test)]
mod tests {
    use crate::core::signal::{Masked, SignalData};

    #[test]
    fn test_bool() {
        let bits = false.bit_iter().collect::<Vec<_>>();

        assert_eq!(bits, [false]);
    }

    #[test]
    fn test_i8() {
        let bits = (-5i8).bit_iter().collect::<Vec<_>>();

        assert_eq!(bits, [true, true, false, true, true, true, true, true]);
    }

    #[test]
    fn test_i8_2() {
        let bits = 5i8.bit_iter().collect::<Vec<_>>();

        assert_eq!(bits, [true, false, true, false, false, false, false, false]);
    }

    #[test]
    fn test_tuple() {
        let bits = (5i8, 255u8).bit_iter().collect::<Vec<_>>();

        assert_eq!(
            bits,
            [
                true, false, true, false, false, false, false, false, true, true, true, true, true,
                true, true, true
            ]
        );
    }

    #[test]
    fn test_tuple_2() {
        let bits = (true, false).bit_iter().collect::<Vec<_>>();

        assert_eq!(bits, [true, false]);
    }

    #[test]
    fn test_masked() {
        let masked: Masked<_,3> = 4.into();
        let bits = masked.bit_iter().collect::<Vec<_>>();

        assert_eq!(bits, [false, false, true]);
    }

    #[test]
    fn test_option() {
        let cases = [
            (None, [false, false]),
            (Some(false), [false, true]),
            (Some(true), [true, true]),
        ];

        for (input, expected) in cases {
            let result = input.bit_iter().collect::<Vec<_>>();
            assert_eq!(&result[..], &expected);
        }
    }
}
