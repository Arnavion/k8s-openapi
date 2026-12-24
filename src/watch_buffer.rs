//! The intermediate storage for the object of a watch event, which may be a secret.

// The names that `serde_json` uses for its `arbitrary_precision` and `raw_value` features.
const NUMBER: &str = "$serde_json::private::Number";
const RAW_VALUE: &str = "$serde_json::private::RawValue";

/// A JSON value whose heap memory is zeroized on drop, and whose deserialization errors do not reveal secrets.
pub(crate) struct WatchBuffer {
    content: Content,
    scope: Scope,
}

/// The content of a JSON value.
enum Content {
    Null,
    Bool(bool),
    // Boxed so that moving the value does not leave copies of the number in the stack.
    Number(std::boxed::Box<Number>),
    String(zeroize::Zeroizing<std::string::String>),
    Array(Items<Self>),
    Object(Items<(std::string::String, Self)>),
}

impl Content {
    // The items must be taken one by one, because `Vec::into_iter` releases the buffer without zeroizing it.
    fn take(&mut self) -> Self {
        core::mem::replace(self, Self::Null)
    }
}

/// A list whose buffer is zeroized before it is released, including the bytes that are not used by the items.
struct Items<T>(std::vec::Vec<T>);

impl<T> Items<T> {
    // `Vec::push` must not be used directly, because it may release the previous buffer without zeroizing it.
    fn push(&mut self, item: T) {
        if self.0.len() == self.0.capacity() {
            let mut items = Self(std::vec::Vec::with_capacity(core::cmp::max(4, self.0.len() * 2)));
            items.0.append(&mut self.0);
            *self = items;
        }
        self.0.push(item);
    }
}

impl<T> Drop for Items<T> {
    fn drop(&mut self) {
        self.0.clear();
        zeroize::Zeroize::zeroize(self.0.spare_capacity_mut());
    }
}

/// A JSON number. Unlike `serde_json::Number`, it is zeroized on drop.
enum Number {
    Unsigned(u64),
    Signed(i64),
    Float(f64),
    // Used only when the `arbitrary_precision` feature of `serde_json` is enabled.
    Text(zeroize::Zeroizing<std::string::String>),
}

impl Drop for Number {
    fn drop(&mut self) {
        match self {
            Self::Unsigned(value) => zeroize::Zeroize::zeroize(value),
            Self::Signed(value) => zeroize::Zeroize::zeroize(value),
            Self::Float(value) => zeroize::Zeroize::zeroize(value),
            Self::Text(value) => zeroize::Zeroize::zeroize(value),
        }
    }
}

impl TryFrom<&Number> for serde_json::Number {
    type Error = serde_json::Error;

    fn try_from(number: &Number) -> Result<Self, Self::Error> {
        match number {
            Number::Unsigned(value) => Ok((*value).into()),
            Number::Signed(value) => Ok((*value).into()),
            Number::Float(value) => Self::from_f64(*value).ok_or_else(|| serde::de::Error::custom("invalid number")),
            Number::Text(value) => value.parse(),
        }
    }
}

/// The place of a value relative to the fields that hold secrets.
#[derive(Clone, Copy)]
enum Scope {
    Open,
    SecretMetadata,
    Secret,
}

impl Scope {
    fn nested(self) -> Self {
        match self {
            Self::Secret => Self::Secret,
            Self::Open | Self::SecretMetadata => Self::Open,
        }
    }

    // This must be kept in sync with the secret fields in `k8s-openapi-codegen-common/src/templates/impl_zeroize.rs`
    fn field(self, struct_name: &str, field_name: &str) -> Self {
        match (self, struct_name, field_name) {
            (Self::SecretMetadata, _, "annotations") |
            (_, "Secret", "data" | "stringData") |
            (_, "TokenRequestStatus" | "TokenReviewSpec", "token") => Self::Secret,
            (Self::Open, "Secret", "metadata") => Self::SecretMetadata,
            _ => self.nested(),
        }
    }
}

impl WatchBuffer {
    /// Whether this is an object of the `Status` kind.
    pub(crate) fn is_status(&self) -> bool {
        let Content::Object(fields) = &self.content else { return false; };
        fields.0.iter().any(|(key, value)| key == "kind" && matches!(value, Content::String(kind) if **kind == "Status"))
    }

    fn invalid_type(&self, expected: &dyn serde::de::Expected) -> serde_json::Error {
        let is_secret = matches!(self.scope, Scope::Secret);
        let unexpected = match &self.content {
            Content::Null => serde::de::Unexpected::Unit,
            Content::Array(_) => serde::de::Unexpected::Seq,
            Content::Object(_) => serde::de::Unexpected::Map,
            Content::Bool(_) if is_secret => serde::de::Unexpected::Other("boolean"),
            Content::String(_) if is_secret => serde::de::Unexpected::Other("string"),
            Content::Number(_) if is_secret => serde::de::Unexpected::Other("number"),
            Content::Bool(value) => serde::de::Unexpected::Bool(*value),
            Content::String(value) => serde::de::Unexpected::Str(value),
            Content::Number(value) => return invalid_number_type(value, expected),
        };
        serde::de::Error::invalid_type(unexpected, expected)
    }
}

// The description of a number depends on the features of `serde_json`, so the error is taken from `serde_json` itself.
fn invalid_number_type(number: &Number, expected: &dyn serde::de::Expected) -> serde_json::Error {
    struct Visitor<'a>(&'a dyn serde::de::Expected);

    impl serde::de::Visitor<'_> for Visitor<'_> {
        type Value = ();

        fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            self.0.fmt(f)
        }
    }

    let result =
        serde_json::Number::try_from(number)
        .and_then(|number| serde::Deserializer::deserialize_unit(serde_json::Value::Number(number), Visitor(expected)));
    match result {
        Ok(()) => serde::de::Error::invalid_type(serde::de::Unexpected::Other("number"), expected),
        Err(err) => err,
    }
}

impl TryFrom<Content> for serde_json::Value {
    type Error = serde_json::Error;

    fn try_from(content: Content) -> Result<Self, Self::Error> {
        Ok(match content {
            Content::Null => Self::Null,
            Content::Bool(value) => Self::Bool(value),
            Content::Number(value) => Self::Number((&*value).try_into()?),
            Content::String(mut value) => Self::String(core::mem::take(&mut *value)),
            Content::Array(mut items) => Self::Array(items.0.iter_mut().map(|item| item.take().try_into()).collect::<Result<_, _>>()?),
            Content::Object(mut fields) =>
                Self::Object(fields.0.iter_mut().map(|(key, value)| Ok((core::mem::take(key), value.take().try_into()?))).collect::<Result<_, Self::Error>>()?),
        })
    }
}

impl<'de> serde::Deserialize<'de> for WatchBuffer {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: serde::Deserializer<'de> {
        Ok(WatchBuffer {
            content: serde::Deserialize::deserialize(deserializer)?,
            scope: Scope::Open,
        })
    }
}

impl<'de> serde::Deserialize<'de> for Content {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: serde::Deserializer<'de> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Content;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("any valid JSON value")
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E> where E: serde::de::Error {
                Ok(Content::Null)
            }

            fn visit_none<E>(self) -> Result<Self::Value, E> where E: serde::de::Error {
                Ok(Content::Null)
            }

            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error> where D: serde::Deserializer<'de> {
                serde::Deserialize::deserialize(deserializer)
            }

            fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E> where E: serde::de::Error {
                Ok(Content::Bool(v))
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> where E: serde::de::Error {
                Ok(Content::Number(std::boxed::Box::new(Number::Signed(v))))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> where E: serde::de::Error {
                Ok(Content::Number(std::boxed::Box::new(Number::Unsigned(v))))
            }

            fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E> where E: serde::de::Error {
                Ok(if v.is_finite() { Content::Number(std::boxed::Box::new(Number::Float(v))) } else { Content::Null })
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> where E: serde::de::Error {
                self.visit_string(v.into())
            }

            fn visit_string<E>(self, v: std::string::String) -> Result<Self::Value, E> where E: serde::de::Error {
                Ok(Content::String(zeroize::Zeroizing::new(v)))
            }

            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error> where A: serde::de::SeqAccess<'de> {
                let mut items = Items(Default::default());
                while let Some(item) = serde::de::SeqAccess::next_element(&mut seq)? {
                    items.push(item);
                }
                Ok(Content::Array(items))
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: serde::de::MapAccess<'de> {
                let mut fields: Items<(std::string::String, Content)> = Items(Default::default());
                let mut positions: std::collections::BTreeMap<std::string::String, usize> = Default::default();

                while let Some(key) = serde::de::MapAccess::next_key::<std::string::String>(&mut map)? {
                    if fields.0.is_empty() && key == NUMBER {
                        return Ok(Content::Number(std::boxed::Box::new(Number::Text(serde::de::MapAccess::next_value(&mut map)?))));
                    }

                    let value = serde::de::MapAccess::next_value(&mut map)?;
                    if let Some(&position) = positions.get(&key) {
                        fields.0[position].1 = value;
                    }
                    else {
                        positions.insert(key.clone(), fields.0.len());
                        fields.push((key, value));
                    }
                }

                Ok(Content::Object(fields))
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

impl serde::de::IntoDeserializer<'_, serde_json::Error> for WatchBuffer {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self::Deserializer {
        self
    }
}

fn visit_array<'de, V>(mut items: Items<Content>, scope: Scope, visitor: V) -> Result<V::Value, serde_json::Error> where V: serde::de::Visitor<'de> {
    let len = items.0.len();
    let mut items = serde::de::value::SeqDeserializer::new(items.0.iter_mut().map(|content| WatchBuffer { content: content.take(), scope }));
    let value = visitor.visit_seq(&mut items)?;
    items.end().map_err(|_: serde_json::Error| serde::de::Error::invalid_length(len, &"fewer elements in array"))?;
    Ok(value)
}

fn visit_object<'de, V>(
    mut fields: Items<(std::string::String, Content)>,
    scope: impl Fn(&str) -> Scope,
    visitor: V,
) -> Result<V::Value, serde_json::Error> where V: serde::de::Visitor<'de> {
    let len = fields.0.len();
    let mut fields = serde::de::value::MapDeserializer::new(fields.0.iter_mut().map(|(key, content)| {
        let scope = scope(key);
        (Key(core::mem::take(key)), WatchBuffer { content: content.take(), scope })
    }));
    let value = visitor.visit_map(&mut fields)?;
    fields.end().map_err(|_: serde_json::Error| serde::de::Error::invalid_length(len, &"fewer elements in map"))?;
    Ok(value)
}

macro_rules! deserialize_if {
    ($($method:ident => $pattern:pat,)*) => {
        $(
            fn $method<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
                if matches!(self.content, $pattern) {
                    self.deserialize_any(visitor)
                }
                else {
                    Err(self.invalid_type(&visitor))
                }
            }
        )*
    };
}

macro_rules! deserialize_number {
    ($($method:ident)*) => {
        $(
            fn $method<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
                if let Content::Number(value) = &self.content {
                    serde_json::Number::try_from(&**value)?.$method(visitor)
                }
                else {
                    Err(self.invalid_type(&visitor))
                }
            }
        )*
    };
}

impl<'de> serde::Deserializer<'de> for WatchBuffer {
    type Error = serde_json::Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        let scope = self.scope.nested();
        match self.content {
            Content::Null => visitor.visit_unit(),
            Content::Bool(value) => visitor.visit_bool(value),
            Content::Number(value) => serde_json::Number::try_from(&*value)?.deserialize_any(visitor),
            // The visitor must not take ownership of the string, because it may drop the string without zeroizing it.
            Content::String(value) => visitor.visit_str(&value),
            Content::Array(items) => visit_array(items, scope, visitor),
            Content::Object(fields) => visit_object(fields, |_| scope, visitor),
        }
    }

    deserialize_if! {
        deserialize_unit => Content::Null,
        deserialize_bool => Content::Bool(_),
        deserialize_char => Content::String(_),
        deserialize_str => Content::String(_),
        deserialize_string => Content::String(_),
        deserialize_identifier => Content::String(_),
        deserialize_bytes => Content::String(_) | Content::Array(_),
        deserialize_byte_buf => Content::String(_) | Content::Array(_),
        deserialize_seq => Content::Array(_),
        deserialize_map => Content::Object(_),
    }

    deserialize_number! {
        deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64 deserialize_i128
        deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64 deserialize_u128
        deserialize_f32 deserialize_f64
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        if let Content::Null = self.content {
            visitor.visit_none()
        }
        else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_unit_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        self.deserialize_unit(visitor)
    }

    fn deserialize_newtype_struct<V>(self, name: &'static str, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        if name == RAW_VALUE {
            serde_json::Value::try_from(self.content)?.deserialize_newtype_struct(name, visitor)
        }
        else {
            visitor.visit_newtype_struct(self)
        }
    }

    fn deserialize_tuple<V>(self, _len: usize, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V>(self, _name: &'static str, _len: usize, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_struct<V>(
        self,
        name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        match self.content {
            Content::Array(items) => visit_array(items, self.scope.nested(), visitor),
            Content::Object(fields) => visit_object(fields, |key| self.scope.field(name, key), visitor),
            _ => Err(self.invalid_type(&visitor)),
        }
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        let scope = self.scope.nested();
        match self.content {
            Content::String(value) => visitor.visit_enum(serde::de::value::StrDeserializer::new(&value)),
            Content::Object(mut fields) if fields.0.len() == 1 => {
                let fields = fields.0.iter_mut().map(|(key, content)| (Key(core::mem::take(key)), WatchBuffer { content: content.take(), scope }));
                visitor.visit_enum(serde::de::value::MapAccessDeserializer::new(serde::de::value::MapDeserializer::new(fields)))
            },
            Content::Object(_) => Err(serde::de::Error::invalid_value(serde::de::Unexpected::Map, &"map with a single key")),
            _ => Err(self.invalid_type(&"string or map")),
        }
    }

    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        visitor.visit_unit()
    }
}

/// An object key, which may also represent a number or a boolean.
struct Key(std::string::String);

impl serde::de::IntoDeserializer<'_, serde_json::Error> for Key {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self::Deserializer {
        self
    }
}

fn invalid_number_key() -> serde_json::Error {
    serde::de::Error::custom("invalid value: expected key to be a number in quotes")
}

macro_rules! deserialize_number_key {
    ($($method:ident)*) => {
        $(
            fn $method<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
                let number: serde_json::Number = self.0.parse().map_err(|_| invalid_number_key())?;
                number.$method(visitor)
            }
        )*
    };
}

impl<'de> serde::Deserializer<'de> for Key {
    type Error = serde_json::Error;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        visitor.visit_string(self.0)
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        match &*self.0 {
            "true" => visitor.visit_bool(true),
            "false" => visitor.visit_bool(false),
            key => Err(serde::de::Error::invalid_type(serde::de::Unexpected::Str(key), &visitor)),
        }
    }

    deserialize_number_key! {
        deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64
        deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64
        deserialize_f32 deserialize_f64
    }

    fn deserialize_i128<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        visitor.visit_i128(self.0.parse().map_err(|_| invalid_number_key())?)
    }

    fn deserialize_u128<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        visitor.visit_u128(self.0.parse().map_err(|_| invalid_number_key())?)
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        visitor.visit_some(self)
    }

    fn deserialize_newtype_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> where V: serde::de::Visitor<'de> {
        visitor.visit_enum(serde::de::value::StringDeserializer::new(self.0))
    }

    serde::forward_to_deserialize_any! {
        char str string bytes byte_buf unit unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}
