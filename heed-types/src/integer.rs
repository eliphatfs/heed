use std::borrow::Cow;
use std::marker::PhantomData;
use std::mem::size_of;

use byteorder::{ByteOrder, ReadBytesExt};
use heed_traits::{BoxedError, BytesDecode, BytesEncode};

/// Encodable version of [`u8`].
pub struct U8;

impl BytesEncode<'_> for U8 {
    type EItem = u8;

    fn bytes_encode(item: &Self::EItem) -> Result<Cow<'_, [u8]>, BoxedError> {
        Ok(Cow::from([*item].to_vec()))
    }
}

impl BytesDecode<'_> for U8 {
    type DItem = u8;

    fn bytes_decode(mut bytes: &'_ [u8]) -> Result<Self::DItem, BoxedError> {
        bytes.read_u8().map_err(Into::into)
    }
}

/// Encodable version of [`i8`].
pub struct I8;

impl BytesEncode<'_> for I8 {
    type EItem = i8;

    fn bytes_encode(item: &Self::EItem) -> Result<Cow<'_, [u8]>, BoxedError> {
        Ok(Cow::from([*item as u8].to_vec()))
    }
}

impl BytesDecode<'_> for I8 {
    type DItem = i8;

    fn bytes_decode(mut bytes: &'_ [u8]) -> Result<Self::DItem, BoxedError> {
        bytes.read_i8().map_err(Into::into)
    }
}

macro_rules! define_type {
    ($name:ident, $native:ident, $read_method:ident, $write_method:ident) => {
        #[doc = "Encodable version of [`"]
        #[doc = stringify!($native)]
        #[doc = "`]."]
        #[doc = ""]
        #[doc = "The byte order used to encode the value is chosen by the `O` type parameter."]
        #[doc = ""]
        #[doc = "# The byte order matters when used as a key"]
        #[doc = ""]
        #[doc = "LMDB stores keys sorted and by default compares their raw bytes, so the byte"]
        #[doc = "order decides the order walked by `Database::iter`, `Database::range` and"]
        #[doc = "`Database::rev_range`, and therefore the result of the lookup-by-comparison"]
        #[doc = "methods like `Database::get_lower_than`."]
        #[doc = ""]
        #[doc = "- With `BigEndian` the bytes of an unsigned integer compare from the most to the"]
        #[doc = "  least significant one and the keys are sorted by numeric value."]
        #[doc = "  Signed integers are still misordered: two's complement marks negative values"]
        #[doc = "  with a leading `1`, which puts them after the non-negative ones."]
        #[doc = "- With `LittleEndian`, and with `NativeEndian` on little-endian platforms,"]
        #[doc = "  the keys are compared from their least significant byte first, which is only"]
        #[doc = "  numeric while every key is below 256: the key `256` is sorted before `1`."]
        #[doc = ""]
        #[doc = "The `IntegerComparator` of the `heed` crate sorts `NativeEndian` `u32` keys,"]
        #[doc = "and `u64` keys on 64-bit platforms, by numeric value. Signed integers have no"]
        #[doc = "known configuration that sorts them by numeric value: `BigEndian` is only"]
        #[doc = "numeric within the negative and the non-negative values, and the"]
        #[doc = "`IntegerComparator` reads the keys as unsigned integers."]

        pub struct $name<O>(PhantomData<O>);

        impl<O: ByteOrder> BytesEncode<'_> for $name<O> {
            type EItem = $native;

            fn bytes_encode(item: &Self::EItem) -> Result<Cow<'_, [u8]>, BoxedError> {
                let mut buf = vec![0; size_of::<Self::EItem>()];
                O::$write_method(&mut buf, *item);
                Ok(Cow::from(buf))
            }
        }

        impl<O: ByteOrder> BytesDecode<'_> for $name<O> {
            type DItem = $native;

            fn bytes_decode(mut bytes: &'_ [u8]) -> Result<Self::DItem, BoxedError> {
                bytes.$read_method::<O>().map_err(Into::into)
            }
        }
    };
}

define_type!(U16, u16, read_u16, write_u16);
define_type!(U32, u32, read_u32, write_u32);
define_type!(U64, u64, read_u64, write_u64);
define_type!(U128, u128, read_u128, write_u128);
define_type!(I16, i16, read_i16, write_i16);
define_type!(I32, i32, read_i32, write_i32);
define_type!(I64, i64, read_i64, write_i64);
define_type!(I128, i128, read_i128, write_i128);
