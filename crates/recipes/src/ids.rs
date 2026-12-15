//! Ids as 0.20.4 makes them: a recipe, meal, cooked entry or shopping item is a random UUID
//! (`3f9c2a1b-7d4e-4c1a-9b2e-0a1b2c3d4e5f`), a photo is 12 hex characters and ".jpg". The randomness comes from the
//! phone (the app logic), so the engine stays testable.

/// A version-4 UUID from 16 random bytes, as Java's `UUID.randomUUID().toString()` writes it.
///
/// ```
/// assert_eq!(recipes::ids::uuid([0; 16]), "00000000-0000-4000-8000-000000000000");
/// ```
pub fn uuid(mut b: [u8; 16]) -> String {
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// A new photo's file name (0.20.4: the first 12 characters of a UUID, then ".jpg").
///
/// ```
/// assert_eq!(recipes::ids::photo_name([0xab; 16]), "abababab-aba.jpg");
/// ```
pub fn photo_name(b: [u8; 16]) -> String {
    let u = uuid(b);
    format!("{}.jpg", u.chars().take(12).collect::<String>())
}
