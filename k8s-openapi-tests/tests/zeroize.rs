//! Checks that no secrets are left in the memory released by `k8s-openapi`.
//!
//! These tests replace the global allocator, so they are separate from all other tests.

#![cfg(feature = "zeroize")]

use k8s_openapi::{
    DeepMerge,
    List,
    api::{
        authentication::v1::{TokenRequest, TokenRequestStatus, TokenReview, TokenReviewSpec},
        core::v1::Secret,
    },
    apimachinery::pkg::apis::meta::v1::WatchEvent,
};

const SECRET_TEXT: &str = "S3CR3T";
const SECRET_BASE64: &str = "UzNDUjNU";
const SECRET_NUMBER: u64 = 7_331_337_733_133;

/// All forms of the secrets that must not be found in the released buffers.
const HEAP_SECRETS: &[&[u8]] = &[
    SECRET_TEXT.as_bytes(),
    SECRET_BASE64.as_bytes(),
    b"7331337733133",
    &SECRET_NUMBER.to_ne_bytes(),
];

/// The forms of the secrets that must not be found in the stack.
///
/// The binary form of the number is not included, because `serde_json` itself leaves it in the stack.
const STACK_SECRETS: &[&[u8]] = &[
    SECRET_TEXT.as_bytes(),
    SECRET_BASE64.as_bytes(),
    b"7331337733133",
];

/// The size of the checked stack area.
const STACK_SIZE: usize = 128 * 1024;

thread_local! {
    static LEAKED_BUFFERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The allocator that counts released buffers with secrets.
struct Detector;

// Safety: Safe because all requests are forwarded to the system allocator with the same arguments.
unsafe impl std::alloc::GlobalAlloc for Detector {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        // The memory is zeroed so that the same secret is not counted twice.
        //
        // Safety: Safe because the caller guarantees that the layout has a non-zero size.
        unsafe { std::alloc::System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        // Safety: Safe because the caller guarantees that the buffer was allocated with this layout and is not released yet.
        if unsafe { count_secrets(HEAP_SECRETS, ptr, layout.size()) } > 0 {
            LEAKED_BUFFERS.set(LEAKED_BUFFERS.get() + 1);
        }

        // Safety: Safe because the caller guarantees that the buffer was allocated with this layout, and `alloc` uses the same allocator.
        unsafe { std::alloc::System.dealloc(ptr, layout); }
    }
}

#[global_allocator]
static DETECTOR: Detector = Detector;

/// Counts secrets in the memory.
///
/// Safety: The caller must guarantee that `len` bytes starting from `ptr` belong to one allocation and can be read.
unsafe fn count_secrets(secrets: &[&[u8]], ptr: *const u8, len: usize) -> usize {
    // Safety: Safe because the index is always less than `len`.
    let byte = |i: usize| unsafe { ptr.add(i).read_volatile() };

    (0..len)
        .filter(|&start| secrets.iter().any(|secret| start + secret.len() <= len && secret.iter().enumerate().all(|(i, &expected)| byte(start + i) == expected)))
        .count()
}

/// Counts secrets left in the stack area below the caller, and erases this area.
#[inline(never)]
fn take_stack_secrets() -> usize {
    let mut area = std::mem::MaybeUninit::<[u8; STACK_SIZE]>::uninit();
    // The compiler must not assume that the area has no meaningful content.
    let ptr = std::hint::black_box(area.as_mut_ptr().cast::<u8>());

    // Safety: Safe because the pointer refers to the local area of the same size.
    let count = unsafe { count_secrets(STACK_SECRETS, ptr, STACK_SIZE) };
    for i in 0..STACK_SIZE {
        // Safety: Safe because the index is less than the size of the local area.
        unsafe { ptr.add(i).write_volatile(0); }
    }
    count
}

/// Runs the operation deep enough for its stack to be inside the checked area.
#[inline(never)]
fn run_in_checked_stack<R>(operation: impl FnOnce() -> R) -> R {
    #[inline(never)]
    fn run<R>(operation: impl FnOnce() -> R) -> R {
        operation()
    }

    let padding = [0_u8; 4096];
    std::hint::black_box(&padding);
    let result = run(operation);
    std::hint::black_box(&padding);
    result
}

/// Returns the result of the operation, the number of leaked buffers, and the number of secrets in the stack.
fn measure<R>(operation: impl FnOnce() -> R) -> (R, usize, usize) {
    take_stack_secrets();
    let leaked_before = LEAKED_BUFFERS.get();
    let result = run_in_checked_stack(operation);
    let leaked_buffers = LEAKED_BUFFERS.get() - leaked_before;
    let stack_secrets = take_stack_secrets();
    (result, leaked_buffers, stack_secrets)
}

/// The result belongs to the caller, so its memory is not checked.
fn check<R>(name: &str, operation: impl FnOnce() -> R) -> R {
    let (result, leaked_buffers, stack_secrets) = measure(operation);
    assert_eq!(leaked_buffers, 0, "{name} released buffers with secrets");
    // Builds without optimizations leave copies of local variables in the stack.
    if !cfg!(debug_assertions) {
        assert_eq!(stack_secrets, 0, "{name} left secrets in the stack");
    }
    result
}

/// Secrets are repeated so that a partially wiped buffer is also detected.
fn fill(template: &str) -> String {
    template
    .replace("$text", &SECRET_TEXT.repeat(40))
    .replace("$base64", &SECRET_BASE64.repeat(40))
    .replace("$long", &SECRET_BASE64.repeat(2000))
    .replace("$number", &SECRET_NUMBER.to_string())
}

fn deserialize<T>(template: &str) -> T where T: serde::de::DeserializeOwned {
    serde_json::from_str(&fill(template)).unwrap_or_else(|err| panic!("couldn't deserialize {template}: {err}"))
}

fn check_drop<T>(template: &str) where T: serde::de::DeserializeOwned {
    let value: T = deserialize(template);
    check(&format!("dropping {} deserialized from {template}", std::any::type_name::<T>()), || drop(value));
}

fn check_success<T>(template: &str) where T: serde::de::DeserializeOwned {
    let input = fill(template);
    let result = check(&format!("deserializing {} from {template}", std::any::type_name::<T>()), || serde_json::from_str::<T>(&input));
    if let Err(err) = result {
        panic!("couldn't deserialize {template}: {err}");
    }
}

fn check_failure<T>(template: &str) -> serde_json::Error where T: serde::de::DeserializeOwned {
    let input = fill(template);
    let result = check(&format!("failing to deserialize {} from {template}", std::any::type_name::<T>()), || serde_json::from_str::<T>(&input));
    match result {
        Ok(_) => panic!("deserialized an invalid value from {template}"),
        Err(err) => err,
    }
}

fn check_merge<T>(current: &str, new: &str) where T: DeepMerge + serde::de::DeserializeOwned {
    let mut current_value: T = deserialize(current);
    let new_value: T = deserialize(new);
    check(&format!("merging {new} into {} deserialized from {current}", std::any::type_name::<T>()), || current_value.merge_from(new_value));
}

#[test]
fn detector_finds_secrets() {
    for secret in HEAP_SECRETS {
        let ((), leaked_buffers, _) = measure(|| drop(std::hint::black_box(secret.to_vec())));
        assert_eq!(leaked_buffers, 1, "the detector should find {secret:?} in the heap");
    }

    for secret in STACK_SECRETS {
        let ((), _, stack_secrets) = measure(|| {
            let mut local = [0_u8; 64];
            local[..secret.len()].copy_from_slice(secret);
            std::hint::black_box(&local);
        });
        assert!(stack_secrets > 0, "the detector should find {secret:?} in the stack");
    }
}

#[test]
fn drop_values() {
    check_drop::<Secret>(r#"{"data":{"key":"$base64"},"stringData":{"key":"$text"}}"#);
    check_drop::<List<Secret>>(r#"{"items":[{"data":{"key":"$base64"}},{"stringData":{"key":"$text"}}]}"#);
    check_drop::<TokenRequest>(r#"{"status":{"token":"$text","expirationTimestamp":"2026-01-01T00:00:00Z"}}"#);
    check_drop::<TokenReview>(r#"{"spec":{"token":"$text"}}"#);
    check_drop::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"data":{"key":"$base64"},"stringData":{"key":"$text"}}}"#);
}

#[test]
fn deserialize_valid() {
    check_success::<Secret>(r#"{"data":{"key":"$base64"},"stringData":{"key":"$text"}}"#);
    check_success::<Secret>(r#"{"data":{"key":"$long"}}"#);
    check_success::<List<Secret>>(r#"{"items":[{"data":{"key":"$base64"}},{"stringData":{"key":"$text"}}]}"#);
    check_success::<TokenRequest>(r#"{"status":{"token":"$text","expirationTimestamp":"2026-01-01T00:00:00Z"}}"#);
    check_success::<TokenReview>(r#"{"spec":{"token":"$text"}}"#);

    let value: serde_json::Value = deserialize(r#"{"data":{"key":"$base64"},"stringData":{"key":"$text"}}"#);
    let result = check("deserializing Secret from Value", || serde_json::from_value::<Secret>(value));
    assert!(result.is_ok(), "couldn't deserialize Secret from Value");
}

#[test]
fn deserialize_invalid() {
    // Invalid field after the secrets
    check_failure::<Secret>(r#"{"data":{"key":"$base64"},"stringData":{"key":"$text"},"type":1}"#);
    check_failure::<TokenRequestStatus>(r#"{"token":"$text","expirationTimestamp":1}"#);
    check_failure::<TokenReviewSpec>(r#"{"token":"$text","audiences":1}"#);

    // Invalid kind
    check_failure::<Secret>(r#"{"data":{"key":"$base64"},"stringData":{"key":"$text"},"kind":"Pod"}"#);

    // Invalid value inside the map
    check_failure::<Secret>(r#"{"data":{"first":"$base64","second":1}}"#);
    check_failure::<Secret>(r#"{"stringData":{"first":"$text","second":1}}"#);

    // Invalid base64
    check_failure::<Secret>(r#"{"data":{"key":"$base64!!"}}"#);

    // Truncated input
    check_failure::<Secret>(r#"{"data":{"key":"$base64"},"stringData":{"key":"$text""#);

    // Invalid field of the containing type
    check_failure::<List<Secret>>(r#"{"items":[{"data":{"key":"$base64"}},{"stringData":{"key":"$text"}},1]}"#);
    check_failure::<List<Secret>>(r#"{"items":[{"data":{"key":"$base64"}}],"metadata":1}"#);
    check_failure::<TokenRequest>(r#"{"status":{"token":"$text","expirationTimestamp":"2026-01-01T00:00:00Z"},"spec":1}"#);
    check_failure::<TokenReview>(r#"{"spec":{"token":"$text"},"status":1}"#);
}

#[test]
fn deserialize_duplicates() {
    // Fields
    check_success::<Secret>(r#"{"data":{"key":"$base64"},"data":{}}"#);
    check_success::<Secret>(r#"{"stringData":{"key":"$text"},"stringData":{}}"#);
    check_success::<TokenRequestStatus>(r#"{"token":"$text","token":"","expirationTimestamp":"2026-01-01T00:00:00Z"}"#);
    check_success::<TokenReviewSpec>(r#"{"token":"$text","token":""}"#);
    check_success::<TokenRequest>(
        r#"{"status":{"token":"$text","expirationTimestamp":"2026-01-01T00:00:00Z"},"status":{"token":"","expirationTimestamp":"2026-01-01T00:00:00Z"}}"#);
    check_success::<TokenReview>(r#"{"spec":{"token":"$text"},"spec":{}}"#);
    check_success::<List<Secret>>(r#"{"items":[{"data":{"key":"$base64"}}],"items":[]}"#);

    // Map keys
    check_success::<Secret>(r#"{"data":{"key":"$base64","key":""}}"#);
    check_success::<Secret>(r#"{"stringData":{"key":"$text","key":""}}"#);
}

#[test]
fn deserialize_watch_event() {
    check_success::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"data":{"key":"$base64"},"stringData":{"key":"$text"}}}"#);
    check_success::<WatchEvent<Secret>>(r#"{"object":{"data":{"key":"$base64"},"stringData":{"key":"$text"}},"type":"ADDED"}"#);

    // Unknown field
    check_success::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"unknown":"$text"}}"#);

    // Duplicate object
    check_success::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"data":{"key":"$base64"},"stringData":{"key":"$text"}},"object":{}}"#);

    // Invalid object
    check_failure::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"data":{"key":1},"stringData":{"key":"$text"}}}"#);
    check_failure::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"data":{"key":"$base64"},"stringData":{"key":"$text"},"type":1}}"#);

    // Truncated input
    check_failure::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"data":{"key":"$base64"},"stringData":{"key":"$text""#);

    // Missing type
    check_failure::<WatchEvent<Secret>>(r#"{"object":{"data":{"key":"$base64"},"stringData":{"key":"$text"}}}"#);

    // Unknown type
    check_failure::<WatchEvent<Secret>>(r#"{"object":{"data":{"key":"$base64"},"stringData":{"key":"$text"}},"type":"UNKNOWN"}"#);
}

#[test]
fn watch_event_errors_have_no_secrets() {
    fn check_error<T>(object: &str) where T: serde::de::DeserializeOwned {
        let template = format!(r#"{{"type":"ADDED","object":{object}}}"#);
        let err = check_failure::<WatchEvent<T>>(&template).to_string();
        // Safety: Safe because the pointer and the length belong to the same string.
        let secrets = unsafe { count_secrets(HEAP_SECRETS, err.as_ptr(), err.len()) };
        assert_eq!(secrets, 0, "the error for {template} should not contain secrets: {err}");
    }

    for value in ["$number", r#""$text""#, r#"["$text"]"#] {
        check_error::<Secret>(&format!(r#"{{"data":{value}}}"#));
        check_error::<Secret>(&format!(r#"{{"stringData":{value}}}"#));
        check_error::<Secret>(&format!(r#"{{"metadata":{{"annotations":{value}}}}}"#));
    }

    for value in ["$number", r#"["$text"]"#, r#"{"nested":"$text"}"#] {
        check_error::<Secret>(&format!(r#"{{"data":{{"key":{value}}}}}"#));
        check_error::<Secret>(&format!(r#"{{"stringData":{{"key":{value}}}}}"#));
        check_error::<Secret>(&format!(r#"{{"metadata":{{"annotations":{{"key":{value}}}}}}}"#));
        check_error::<TokenRequest>(&format!(r#"{{"status":{{"token":{value}}}}}"#));
        check_error::<TokenReview>(&format!(r#"{{"spec":{{"token":{value}}}}}"#));
    }
}

#[test]
fn merge() {
    check_merge::<Secret>(
        r#"{"data":{"key":"$base64"},"stringData":{"key":"$text"}}"#,
        r#"{"data":{"key":"bmV3"},"stringData":{"key":"new"}}"#);
    check_merge::<List<Secret>>(
        r#"{"items":[{"metadata":{"name":"name"},"data":{"key":"$base64"},"stringData":{"key":"$text"}}]}"#,
        r#"{"items":[{"metadata":{"name":"name"},"data":{"key":"bmV3"},"stringData":{"key":"new"}}]}"#);
    check_merge::<TokenRequest>(
        r#"{"status":{"token":"$text","expirationTimestamp":"2026-01-01T00:00:00Z"}}"#,
        r#"{"status":{"token":"new","expirationTimestamp":"2026-01-01T00:00:00Z"}}"#);
    check_merge::<TokenReview>(r#"{"spec":{"token":"$text"}}"#, r#"{"spec":{"token":"new"}}"#);
}

#[test]
fn serialize() {
    let secret: Secret = deserialize(r#"{"data":{"key":"$base64"},"stringData":{"key":"$text"}}"#);
    let result = check("serializing Secret to Value", || serde_json::to_value(&secret));
    assert!(result.is_ok(), "couldn't serialize Secret to Value");
}

#[test]
fn secret_annotations() {
    check_drop::<Secret>(r#"{"metadata":{"annotations":{"key":"$text"}}}"#);
    check_drop::<List<Secret>>(r#"{"items":[{"metadata":{"annotations":{"key":"$text"}}}]}"#);
    check_drop::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"metadata":{"annotations":{"key":"$text"}}}}"#);

    check_success::<Secret>(r#"{"metadata":{"annotations":{"key":"$text"}}}"#);
    check_success::<List<Secret>>(r#"{"items":[{"metadata":{"annotations":{"key":"$text"}}}]}"#);
    check_success::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"metadata":{"annotations":{"key":"$text"}}}}"#);

    // Duplicates
    check_success::<Secret>(r#"{"metadata":{"annotations":{"key":"$text"}},"metadata":{}}"#);
    check_success::<Secret>(r#"{"metadata":{"annotations":{"key":"$text"},"annotations":{}}}"#);
    check_success::<Secret>(r#"{"metadata":{"annotations":{"key":"$text","key":""}}}"#);

    // Errors
    check_failure::<Secret>(r#"{"metadata":{"annotations":{"key":"$text"}},"type":1}"#);
    check_failure::<Secret>(r#"{"metadata":{"annotations":{"key":"$text"},"labels":1}}"#);
    check_failure::<Secret>(r#"{"metadata":{"annotations":{"first":"$text","second":1}}}"#);
    check_failure::<List<Secret>>(r#"{"items":[{"metadata":{"annotations":{"key":"$text"}}},1]}"#);
    check_failure::<WatchEvent<Secret>>(r#"{"type":"ADDED","object":{"metadata":{"annotations":{"key":"$text"}},"type":1}}"#);

    check_merge::<Secret>(r#"{"metadata":{"annotations":{"key":"$text"}}}"#, r#"{"metadata":{"annotations":{"key":"new"}}}"#);
}
