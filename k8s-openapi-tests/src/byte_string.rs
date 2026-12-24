//! Tests of the base64 conversions of `ByteString`.

use k8s_openapi::{serde_json, ByteString};

#[test]
fn deserialize_from_str_and_value() {
    for (input, expected) in [
        (r#""azhzLW9wZW5hcGk=""#, &b"k8s-openapi"[..]),
        (r#""""#, &b""[..]),
        ("null", &b""[..]),
    ] {
        let from_str: ByteString = serde_json::from_str(input).expect("couldn't deserialize ByteString from a string");
        assert_eq!(from_str.0, expected, "ByteString deserialized from the string {input} has unexpected bytes");

        let value: serde_json::Value = serde_json::from_str(input).expect("couldn't deserialize Value");
        let from_value: ByteString = serde_json::from_value(value).expect("couldn't deserialize ByteString from a Value");
        assert_eq!(from_value.0, expected, "ByteString deserialized from the Value {input} has unexpected bytes");
    }
}

#[test]
fn round_trip() {
    for len in [0, 1, 2, 3, 4, 5, 1000] {
        let expected = ByteString((0..=u8::MAX).cycle().take(len).collect());
        let value = serde_json::to_value(&expected).expect("couldn't serialize ByteString");
        let actual: ByteString = serde_json::from_value(value).expect("couldn't deserialize ByteString");
        assert_eq!(actual, expected, "ByteString of {len} bytes changed after serialization and deserialization");
    }
}

#[test]
fn deserialize_invalid_base64() {
    for input in [r#""azhz!""#, r#""azhzL""#, r#""azhzLW9wZW5hcGk""#] {
        serde_json::from_str::<ByteString>(input).expect_err("deserialized ByteString from an invalid string");

        let value: serde_json::Value = serde_json::from_str(input).expect("couldn't deserialize Value");
        serde_json::from_value::<ByteString>(value).expect_err("deserialized ByteString from an invalid Value");
    }
}

#[cfg(feature = "zeroize")]
#[test]
fn zeroize() {
    use zeroize::Zeroize;

    let mut actual = ByteString(b"k8s-openapi".to_vec());
    actual.zeroize();
    assert_eq!(actual.0, b"", "ByteString is not empty after zeroization");
}
