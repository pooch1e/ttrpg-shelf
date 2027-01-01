//! Tests for keys: saving, replacing and removing, and how often the keychain
//! is asked.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use super::{Keys, SecretStore};
use crate::{Problem, Provider};

/// A keychain in memory, which counts reads and can be made to fail.
#[derive(Clone, Default)]
struct FakeKeychain(Arc<Mutex<Contents>>);

#[derive(Default)]
struct Contents {
    secrets: HashMap<String, String>,
    reads: u32,
    is_locked: bool,
}

impl FakeKeychain {
    fn contents(&self) -> Result<std::sync::MutexGuard<'_, Contents>, String> {
        let contents = self.0.lock().unwrap();
        if contents.is_locked {
            return Err("locked".into());
        }
        Ok(contents)
    }

    fn set_locked(&self, is_locked: bool) {
        self.0.lock().unwrap().is_locked = is_locked;
    }
}

impl SecretStore for FakeKeychain {
    fn read(&self, name: &str) -> Result<Option<String>, String> {
        let mut contents = self.contents()?;
        contents.reads += 1;
        Ok(contents.secrets.get(name).cloned())
    }

    fn write(&self, name: &str, secret: &str) -> Result<(), String> {
        self.contents()?.secrets.insert(name.into(), secret.into());
        Ok(())
    }

    fn remove(&self, name: &str) -> Result<(), String> {
        self.contents()?.secrets.remove(name);
        Ok(())
    }
}

#[test]
fn each_provider_has_its_own_key() {
    let keychain = FakeKeychain::default();
    let keys = Keys::new(keychain.clone());
    keys.set(Provider::Claude, "first").unwrap();
    keys.set(Provider::DeepSeek, "other").unwrap();
    keys.set(Provider::Claude, "second").unwrap();

    // Read by a fresh start of the app, so it must have reached the keychain.
    let keys = Keys::new(keychain);
    assert_eq!(keys.get(Provider::Claude), Ok(Some("second".into())));
    keys.remove(Provider::Claude).unwrap();
    assert_eq!(keys.get(Provider::Claude), Ok(None));
    assert_eq!(keys.get(Provider::DeepSeek), Ok(Some("other".into())));
}

#[test]
fn a_removed_key_is_gone_from_the_keychain() {
    let keychain = FakeKeychain::default();
    Keys::new(keychain.clone())
        .set(Provider::Claude, "key")
        .unwrap();
    Keys::new(keychain.clone())
        .remove(Provider::Claude)
        .unwrap();
    assert_eq!(Keys::new(keychain).get(Provider::Claude), Ok(None));
}

#[test]
fn the_keychain_is_asked_once_for_each_provider() {
    let keychain = FakeKeychain::default();
    keychain.write("claude", "key").unwrap();
    let keys = Keys::new(keychain.clone());
    for _ in 0..3 {
        assert_eq!(keys.get(Provider::Claude), Ok(Some("key".into())));
        assert_eq!(keys.get(Provider::DeepSeek), Ok(None));
    }
    assert_eq!(keychain.contents().unwrap().reads, 2);
}

#[test]
fn a_pasted_key_loses_the_space_around_it() {
    let keys = Keys::new(FakeKeychain::default());
    keys.set(Provider::Claude, " key\n").unwrap();
    assert_eq!(keys.get(Provider::Claude), Ok(Some("key".into())));
    assert_eq!(keys.set(Provider::Claude, " \n"), Err(Problem::NoKey));
    assert_eq!(keys.get(Provider::Claude), Ok(Some("key".into())));
}

#[test]
fn a_locked_keychain_is_reported_and_asked_again_later() {
    let keychain = FakeKeychain::default();
    let keys = Keys::new(keychain.clone());
    keys.set(Provider::Claude, "old").unwrap();
    let keys = Keys::new(keychain.clone());
    keychain.set_locked(true);
    let locked = Problem::Keychain("locked".into());
    assert_eq!(keys.get(Provider::Claude), Err(locked.clone()));
    assert_eq!(keys.set(Provider::Claude, "new"), Err(locked.clone()));
    assert_eq!(keys.remove(Provider::Claude), Err(locked));
    keychain.set_locked(false);
    assert_eq!(keys.get(Provider::Claude), Ok(Some("old".into())));
}
