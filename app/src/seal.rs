//! Keeps names and jokes unreadable in the data file. Windows holds the key, for this Windows account only.
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Cryptography::*;

const NONCE: usize = 12;
const TAG: usize = 16;
pub struct Seal { key: BCRYPT_KEY_HANDLE, names: [u8; 32] }
// Windows lets any thread use the key; the store is behind a lock all the same
unsafe impl Send for Seal {}
impl Drop for Seal { fn drop(&mut self) { unsafe { BCryptDestroyKey(self.key) }; } }

impl Seal {
    /// A new secret, and the form of it that can be written down: only this Windows account can open that.
    pub fn new() -> Option<(Seal, Vec<u8>)> {
        let mut secret = random::<64>()?;
        let kept = account(&secret, true)?;
        let s = Self::from(&secret);
        secret.fill(0);
        Some((s?, kept))
    }
    pub fn open(kept: &[u8]) -> Option<Seal> { let mut secret = account(kept, false)?; let s = Self::from(&secret); secret.fill(0); s }
    fn from(secret: &[u8]) -> Option<Seal> {
        let (key, names) = (secret.get(..32)?, secret.get(32..64)?.try_into().ok()?);
        let mut h = null_mut();
        (unsafe { BCryptGenerateSymmetricKey(BCRYPT_AES_GCM_ALG_HANDLE, &mut h, null_mut(), 0, key.as_ptr(), 32, 0) } == 0).then_some(Seal { key: h, names })
    }
    /// The same name always gives the same mark, so it can be looked up, but the mark does not give the name.
    pub fn mark(&self, name: &str) -> String {
        let mut out = [0u8; 32];
        let r = unsafe { BCryptHash(BCRYPT_HMAC_SHA256_ALG_HANDLE, self.names.as_ptr(), 32, name.as_ptr(), name.len() as u32, out.as_mut_ptr(), 32) };
        assert_eq!(r, 0, "hmac");
        hex(&out)
    }
    /// AES-256-GCM: a fresh nonce, the tag, then the text.
    pub fn close(&self, parts: &[&str]) -> Option<Vec<u8>> {
        let text = parts.join("\0");
        let mut nonce = random::<NONCE>()?;
        let mut tag = [0u8; TAG];
        let mut out = vec![0u8; text.len()];
        let (i, mut n) = (info(&mut nonce, &mut tag), 0);
        if unsafe { BCryptEncrypt(self.key, text.as_ptr(), text.len() as u32, &i as *const _ as _, null_mut(), 0, out.as_mut_ptr(), out.len() as u32, &mut n, 0) } != 0 { return None }
        Some([&nonce[..], &tag[..], &out[..]].concat())
    }
    /// None when it was changed, or closed with another key.
    pub fn read(&self, b: &[u8]) -> Option<Vec<String>> {
        let (mut nonce, mut tag): ([u8; NONCE], [u8; TAG]) = (b.get(..NONCE)?.try_into().ok()?, b.get(NONCE..NONCE + TAG)?.try_into().ok()?);
        let text = &b[NONCE + TAG..];
        let mut out = vec![0u8; text.len()];
        let (i, mut n) = (info(&mut nonce, &mut tag), 0);
        if unsafe { BCryptDecrypt(self.key, text.as_ptr(), text.len() as u32, &i as *const _ as _, null_mut(), 0, out.as_mut_ptr(), out.len() as u32, &mut n, 0) } != 0 { return None }
        Some(String::from_utf8(out).ok()?.split('\0').map(Into::into).collect())
    }
}
fn info(nonce: &mut [u8; NONCE], tag: &mut [u8; TAG]) -> BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
    BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO { cbSize: size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32, dwInfoVersion: BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION, pbNonce: nonce.as_mut_ptr(), cbNonce: NONCE as u32, pbTag: tag.as_mut_ptr(), cbTag: TAG as u32, ..unsafe { std::mem::zeroed() } }
}
fn random<const N: usize>() -> Option<[u8; N]> { let mut b = [0u8; N]; (unsafe { BCryptGenRandom(null_mut(), b.as_mut_ptr(), N as u32, BCRYPT_USE_SYSTEM_PREFERRED_RNG) } == 0).then_some(b) }
/// Windows' own lock, tied to the signed-in account.
fn account(b: &[u8], lock: bool) -> Option<Vec<u8>> {
    let from = CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as _ };
    let mut to = CRYPT_INTEGER_BLOB { cbData: 0, pbData: null_mut() };
    unsafe {
        let ok = if lock { CryptProtectData(&from, null(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut to) } else { CryptUnprotectData(&from, null_mut(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut to) };
        if ok == 0 || to.pbData.is_null() { return None }
        let out = std::slice::from_raw_parts(to.pbData, to.cbData as usize).to_vec();
        std::slice::from_raw_parts_mut(to.pbData, to.cbData as usize).fill(0);
        LocalFree(to.pbData as _);
        Some(out)
    }
}
pub fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opens_only_with_its_own_key() {
        let (a, kept) = Seal::new().unwrap();
        let (other, _) = Seal::new().unwrap();
        let again = Seal::open(&kept).unwrap();
        let b = a.close(&["figma", "Figma \u{1f5a4}", ""]).unwrap();
        assert_eq!(again.read(&b).unwrap(), ["figma", "Figma \u{1f5a4}", ""]);
        assert_ne!(b, a.close(&["figma", "Figma \u{1f5a4}", ""]).unwrap(), "never the same twice");
        assert!(other.read(&b).is_none());
        for i in 0..b.len() { let mut c = b.clone(); c[i] ^= 1; assert!(a.read(&c).is_none(), "byte {i}") }
        assert!(a.read(&b[..20]).is_none());
        assert_eq!(a.mark("figma"), again.mark("figma")); assert_ne!(a.mark("figma"), other.mark("figma"));
        assert!(Seal::open(b"not a key").is_none());
    }
}
