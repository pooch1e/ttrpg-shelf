//! Keys — where API keys are kept: the system keychain, and nowhere on disk.
//! Each is read from it once and then remembered until the app closes, because
//! macOS can ask for permission every time.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use crate::{Problem, Provider};

/// Somewhere that keeps secrets, by name.
pub trait SecretStore: Send + Sync {
    fn read(&self, name: &str) -> Result<Option<String>, String>;
    fn write(&self, name: &str, secret: &str) -> Result<(), String>;
    /// Removing one that isn't there is fine.
    fn remove(&self, name: &str) -> Result<(), String>;
}

/// The macOS Keychain, or its equivalent on other systems.
pub struct SystemKeychain {
    /// Shown by the keychain as what the secret belongs to.
    pub service: String,
}

impl SystemKeychain {
    fn entry(&self, name: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(&self.service, name).map_err(|error| error.to_string())
    }
}

impl SecretStore for SystemKeychain {
    fn read(&self, name: &str) -> Result<Option<String>, String> {
        match self.entry(name)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    fn write(&self, name: &str, secret: &str) -> Result<(), String> {
        self.entry(name)?
            .set_password(secret)
            .map_err(|error| error.to_string())
    }

    fn remove(&self, name: &str) -> Result<(), String> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }
}

pub struct Keys {
    store: Box<dyn SecretStore>,
    /// `None` for a provider known to have no key.
    remembered: Mutex<HashMap<Provider, Option<String>>>,
}

impl Keys {
    pub fn new(store: impl SecretStore + 'static) -> Self {
        Self {
            store: Box::new(store),
            remembered: Mutex::default(),
        }
    }

    pub fn get(&self, provider: Provider) -> Result<Option<String>, Problem> {
        let mut remembered = self.remembered()?;
        if let Some(key) = remembered.get(&provider) {
            return Ok(key.clone());
        }
        let key = self.store.read(provider.id()).map_err(Problem::Keychain)?;
        remembered.insert(provider, key.clone());
        Ok(key)
    }

    /// Saves a key in place of any other for that provider.
    pub fn set(&self, provider: Provider, key: &str) -> Result<(), Problem> {
        let key = key.trim();
        if key.is_empty() {
            return Err(Problem::NoKey);
        }
        let mut remembered = self.remembered()?;
        self.store
            .write(provider.id(), key)
            .map_err(Problem::Keychain)?;
        remembered.insert(provider, Some(key.to_owned()));
        Ok(())
    }

    pub fn remove(&self, provider: Provider) -> Result<(), Problem> {
        let mut remembered = self.remembered()?;
        self.store
            .remove(provider.id())
            .map_err(Problem::Keychain)?;
        remembered.insert(provider, None);
        Ok(())
    }

    fn remembered(&self) -> Result<MutexGuard<'_, HashMap<Provider, Option<String>>>, Problem> {
        self.remembered
            .lock()
            .map_err(|_| Problem::Keychain("it was interrupted".into()))
    }
}

#[cfg(test)]
mod tests;
