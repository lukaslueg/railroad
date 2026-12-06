use std::{
    borrow::Cow,
    collections::{HashMap, hash_map::Entry},
    fmt,
    ops::{Add, AddAssign},
};

/// Custom SVG attributes indexed by their validated names.
pub type Attributes = HashMap<AttributeName, AttributeValue>;

/// An XML 1.0 qualified name suitable for an SVG attribute.
///
/// The prefix of a qualified name must be bound in the surrounding SVG.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttributeName(Cow<'static, str>);

impl AttributeName {
    /// Validate and copy an attribute name from a string slice.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributeName`] if `name` is not an XML 1.0 qualified name.
    pub fn new(name: &str) -> Result<Self, InvalidAttributeName> {
        is_xml_qname(name)
            .then(|| Self(Cow::Owned(name.to_owned())))
            .ok_or(InvalidAttributeName)
    }

    /// Validate and borrow a static name. Use [`attr_name!`](crate::attr_name)
    /// to force validation at compile time.
    ///
    /// # Panics
    ///
    /// Panics if `name` is not an XML 1.0 qualified name.
    #[must_use]
    pub const fn from_static(name: &'static str) -> Self {
        assert!(is_xml_qname(name), "invalid SVG attribute name");
        Self(Cow::Borrowed(name))
    }

    /// Borrow the validated name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for AttributeName {
    type Error = InvalidAttributeName;

    fn try_from(name: &str) -> Result<Self, Self::Error> {
        Self::new(name)
    }
}

impl TryFrom<String> for AttributeName {
    type Error = InvalidAttributeName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        is_xml_qname(&name)
            .then_some(Self(Cow::Owned(name)))
            .ok_or(InvalidAttributeName)
    }
}

impl fmt::Display for AttributeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A string that does not conform to XML 1.0 qualified-name syntax.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidAttributeName;

impl fmt::Display for InvalidAttributeName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid SVG attribute name")
    }
}

impl std::error::Error for InvalidAttributeName {}

/// An SVG attribute value whose characters must be allowed by XML 1.0.
///
/// Pass the literal value. The renderer escapes it when writing SVG.
/// Conversions from primitive integers and floats use their standard
/// [`Display`](fmt::Display) representation.
/// Callers using [`Self::from_string_unchecked`] are responsible for character validity.
///
/// Use `+` or `+=` to concatenate values. Include any separator explicitly.
///
/// ```
/// use railroad::attr_value;
///
/// let mut classes = attr_value!("railroad") + attr_value!(" railroad-theme-dark");
/// classes += attr_value!(" example");
/// assert_eq!(classes.as_str(), "railroad railroad-theme-dark example");
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AttributeValue(Cow<'static, str>);

impl AttributeValue {
    /// Take ownership of a string without checking its XML character validity.
    ///
    /// Use this when every character in `value` is already known to be allowed
    /// by XML 1.0. Passing a forbidden character such as NUL can produce malformed SVG.
    ///
    /// ```
    /// use railroad::AttributeValue;
    ///
    /// let (width, height) = (100, 50);
    /// let view_box = AttributeValue::from_string_unchecked(format!("0 0 {width} {height}"));
    /// assert_eq!(view_box.as_str(), "0 0 100 50");
    /// ```
    #[must_use]
    pub fn from_string_unchecked(value: String) -> Self {
        Self(Cow::Owned(value))
    }

    /// Validate and copy an attribute value from a string.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributeValue`] if `value` contains a character forbidden by XML 1.0.
    pub fn new(value: &str) -> Result<Self, InvalidAttributeValue> {
        is_valid_attribute_value(value)
            .then(|| Self(Cow::Owned(value.to_owned())))
            .ok_or(InvalidAttributeValue)
    }

    /// Validate and borrow a static value. Use [`attr_value!`](crate::attr_value)
    /// to force validation at compile time.
    ///
    /// # Panics
    ///
    /// Panics if `value` contains a character forbidden by XML 1.0.
    #[must_use]
    pub const fn from_static(value: &'static str) -> Self {
        assert!(
            is_valid_attribute_value(value),
            "invalid SVG attribute value"
        );
        Self(Cow::Borrowed(value))
    }

    /// Borrow the validated value before XML escaping.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for AttributeValue {
    type Error = InvalidAttributeValue;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl TryFrom<String> for AttributeValue {
    type Error = InvalidAttributeValue;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        is_valid_attribute_value(&value)
            .then_some(Self(Cow::Owned(value)))
            .ok_or(InvalidAttributeValue)
    }
}

impl Add for AttributeValue {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self {
        self += rhs;
        self
    }
}

impl AddAssign for AttributeValue {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

// Primitive numbers format using only characters allowed by XML 1.0.
macro_rules! impl_numeric_attribute_value {
    ($($ty:ty),+ $(,)?) => {
        $(
            impl From<$ty> for AttributeValue {
                fn from(value: $ty) -> Self {
                    Self::from_string_unchecked(value.to_string())
                }
            }
        )+
    };
}

impl_numeric_attribute_value!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64,
);

impl fmt::Display for AttributeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A string containing a character forbidden by XML 1.0.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidAttributeValue;

impl fmt::Display for InvalidAttributeValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid SVG attribute value")
    }
}

impl std::error::Error for InvalidAttributeValue {}

/// Access the custom attributes on the outer SVG element of a node.
///
/// Nodes should implement this trait if they allow access to attributes on their enclosing element.
/// The wrapper-types ensure that attribute names / values do not escape the markup.
///
/// Attributes supplied by the node during rendering take precedence over custom
/// values for the same name.
///
/// ```
/// use railroad::{AttributeName, HasAttributes, Node, Terminal, attr_name, attr_value, svg};
///
/// let mut terminal = Terminal::new("item".to_owned());
/// terminal.attr(attr_name!("data-id")).or_insert(attr_value!("example"));
///
/// let attr1: AttributeName = attr_name!("foobar"); // Compile-time validated, no allocation
/// let attr2: AttributeName = AttributeName::from_static(&["foo", "foobar"][1]); // Run-time validated, no allocation
/// let attr3: AttributeName = AttributeName::new(&format!("bar{}", "foo")).unwrap(); // Run-time validated, allocated
///
/// terminal.attr(attr1).or_insert(attr_value!("bar"));
/// terminal.attr(attr2).and_modify(|v| *v += attr_value!(" is not foo"));
/// terminal.attr(attr3).or_insert(12345.into());
///
/// let mut out = String::new();
/// let mut renderer = svg::Renderer::new(&mut out);
/// terminal.render(&mut renderer, 0, 0, svg::HDir::LTR).unwrap();
///
/// assert!(out.contains(r#"data-id="example""#));
/// assert!(out.contains(r#"foobar="bar is not foo""#));
/// assert!(out.contains(r#"barfoo="12345""#));
/// ```
pub trait HasAttributes {
    /// Return the map entry for a validated attribute name.
    fn attr(&mut self, name: AttributeName) -> Entry<'_, AttributeName, AttributeValue>;

    /// Validate a runtime name before accessing its entry.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributeName`] for an invalid XML qualified name.
    fn try_attr(
        &mut self,
        name: &str,
    ) -> Result<Entry<'_, AttributeName, AttributeValue>, InvalidAttributeName> {
        Ok(self.attr(AttributeName::new(name)?))
    }
}

macro_rules! impl_has_attributes {
    ($ty:ident $(<$($param:ident),+>)?, $field:ident, $doc:literal $(,)?) => {
        #[doc = $doc]
        impl $(<$($param),+>)? $crate::HasAttributes for $ty $(<$($param),+>)? {
            fn attr(
                &mut self,
                name: $crate::AttributeName,
            ) -> std::collections::hash_map::Entry<'_, $crate::AttributeName, $crate::AttributeValue>
            {
                self.$field.entry(name)
            }
        }
    };
}
pub(crate) use impl_has_attributes;

/// Validate a string literal as an [`AttributeName`] at compile time.
///
/// ```compile_fail,E0080
/// let name = railroad::attr_name!("foo bar");
/// ```
#[macro_export]
macro_rules! attr_name {
    ($name:literal $(,)?) => {
        const { $crate::AttributeName::from_static($name) }
    };
}

/// Validate a string literal as an [`AttributeValue`] at compile time.
///
/// ```compile_fail,E0080
/// let value = railroad::attr_value!("\0");
/// ```
#[macro_export]
macro_rules! attr_value {
    ($value:literal $(,)?) => {
        const { $crate::AttributeValue::from_static($value) }
    };
}

/// Check XML 1.0 qualified-name syntax. The name must be an NCName or two
/// NCNames separated by a colon. Prefix bindings depend on the surrounding SVG.
pub(crate) const fn is_xml_qname(name: &str) -> bool {
    let bytes = name.as_bytes();
    let mut index = 0;
    let mut starts_part = true;
    let mut has_prefix = false;
    while index < bytes.len() {
        let (code, width) = code_point_at(bytes, index);
        if starts_part {
            if !is_ncname_start(code) {
                return false;
            }
            starts_part = false;
        } else if code == b':' as u32 && !has_prefix {
            starts_part = true;
            has_prefix = true;
        } else if !is_ncname_char(code) {
            return false;
        }
        index += width;
    }
    !starts_part
}

// XML 1.0 NameStartChar and NameChar with the colon reserved for the QName separator.
const fn is_ncname_start(code: u32) -> bool {
    matches!(
        code,
        0x41..=0x5A | 0x5F | 0x61..=0x7A | 0xC0..=0xD6 | 0xD8..=0xF6
            | 0xF8..=0x2FF | 0x370..=0x37D | 0x37F..=0x1FFF | 0x200C..=0x200D
            | 0x2070..=0x218F | 0x2C00..=0x2FEF | 0x3001..=0xD7FF
            | 0xF900..=0xFDCF | 0xFDF0..=0xFFFD | 0x10000..=0xEFFFF
    )
}

const fn is_ncname_char(code: u32) -> bool {
    is_ncname_start(code)
        || matches!(code, 0x2D..=0x2E | 0x30..=0x39 | 0xB7 | 0x300..=0x36F | 0x203F..=0x2040)
}

/// Check that every character is permitted by XML 1.0's `Char` production.
/// The serializer still needs to escape the value when it writes the attribute.
const fn is_valid_attribute_value(value: &str) -> bool {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let (code, width) = code_point_at(bytes, index);
        if !is_xml_char(code) {
            return false;
        }
        index += width;
    }
    true
}

pub(crate) const fn is_xml_char(code: u32) -> bool {
    matches!(
        code,
        0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF
    )
}

// The callers pass valid UTF-8 from a str and advance by one code point at a time.
pub(crate) const fn code_point_at(bytes: &[u8], index: usize) -> (u32, usize) {
    let first = bytes[index];
    let (mut code, width) = match first {
        0x00..=0x7F => (first as u32, 1),
        0xC0..=0xDF => ((first & 0x1F) as u32, 2),
        0xE0..=0xEF => ((first & 0x0F) as u32, 3),
        _ => ((first & 0x07) as u32, 4),
    };
    let mut offset = 1;
    while offset < width {
        code = (code << 6) | (bytes[index + offset] & 0x3F) as u32;
        offset += 1;
    }
    (code, width)
}
