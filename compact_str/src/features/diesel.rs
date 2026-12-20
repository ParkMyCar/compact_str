#![cfg_attr(docsrs, doc(cfg(feature = "diesel")))]

// Copied and adapted from
// <https://github.com/diesel-rs/diesel/blob/ab70dd5ed1f96926a3e8d98ab42636eaac1e1594/diesel/src/type_impls/primitives.rs>

use diesel::{backend, deserialize, expression, serialize, sql_types};

use crate::CompactString;

#[derive(deserialize::FromSqlRow)]
#[diesel(foreign_derive)]
#[allow(dead_code)]
struct CompactStringProxy(CompactString);

// The `AsExpression` impls below are what `#[derive(AsExpression)]` with
// `#[diesel(foreign_derive)]` used to generate. We write them out by hand because, starting with
// `diesel_derives` 2.4.0, `foreign_derive` additionally emits impls for `Rc<CompactString>` and
// `Arc<CompactString>`, which violate the orphan rule outside of `diesel` itself (E0117).
// `foreign_derive` is meant for `diesel`'s own internal use.
//
// `Bound` is the same (doc-hidden) type the derive's expansion references from this crate.
type Bound<ST, T> = diesel::internal::derives::as_expression::Bound<ST, T>;

impl expression::AsExpression<sql_types::Text> for CompactString {
    type Expression = Bound<sql_types::Text, Self>;

    fn as_expression(self) -> Self::Expression {
        Bound::new(self)
    }
}

impl expression::AsExpression<sql_types::Nullable<sql_types::Text>> for CompactString {
    type Expression = Bound<sql_types::Nullable<sql_types::Text>, Self>;

    fn as_expression(self) -> Self::Expression {
        Bound::new(self)
    }
}

impl expression::AsExpression<sql_types::Text> for &CompactString {
    type Expression = Bound<sql_types::Text, Self>;

    fn as_expression(self) -> Self::Expression {
        Bound::new(self)
    }
}

impl expression::AsExpression<sql_types::Nullable<sql_types::Text>> for &CompactString {
    type Expression = Bound<sql_types::Nullable<sql_types::Text>, Self>;

    fn as_expression(self) -> Self::Expression {
        Bound::new(self)
    }
}

impl expression::AsExpression<sql_types::Text> for &&CompactString {
    type Expression = Bound<sql_types::Text, Self>;

    fn as_expression(self) -> Self::Expression {
        Bound::new(self)
    }
}

impl expression::AsExpression<sql_types::Nullable<sql_types::Text>> for &&CompactString {
    type Expression = Bound<sql_types::Nullable<sql_types::Text>, Self>;

    fn as_expression(self) -> Self::Expression {
        Bound::new(self)
    }
}

impl<DB> serialize::ToSql<sql_types::Nullable<sql_types::Text>, DB> for CompactString
where
    DB: backend::Backend,
    Self: serialize::ToSql<sql_types::Text, DB>,
{
    fn to_sql<'b>(&'b self, out: &mut serialize::Output<'b, '_, DB>) -> serialize::Result {
        serialize::ToSql::<sql_types::Text, DB>::to_sql(self, out)
    }
}

impl<ST, DB> deserialize::FromSql<ST, DB> for CompactString
where
    DB: backend::Backend,
    *const str: deserialize::FromSql<ST, DB>,
{
    fn from_sql(bytes: DB::RawValue<'_>) -> deserialize::Result<Self> {
        let str_ptr = <*const str as deserialize::FromSql<ST, DB>>::from_sql(bytes)?;
        if !str_ptr.is_null() {
            // SAFETY: We just checked that `str_ptr` is not null, and `from_sql()` should return
            // a valid pointer to an `str`.
            let string = unsafe { &*str_ptr };
            Ok(string.into())
        } else {
            Ok(CompactString::new(""))
        }
    }
}

impl<DB> serialize::ToSql<sql_types::Text, DB> for CompactString
where
    DB: backend::Backend,
    str: serialize::ToSql<sql_types::Text, DB>,
{
    fn to_sql<'b>(&'b self, out: &mut serialize::Output<'b, '_, DB>) -> serialize::Result {
        self.as_str().to_sql(out)
    }
}
