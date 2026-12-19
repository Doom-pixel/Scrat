use crate::constants::KEYRING_SERVICE;
use crate::models::{ScratError, ScratResult};
use keyring::Entry;

pub fn set_api_key(provider_id: &str, api_key: &str) -> ScratResult<()> {
    let entry = Entry::new(KEYRING_SERVICE, provider_id)
        .map_err(|e| ScratError::Keyring(e.to_string()))?;
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        let _ = entry.delete_credential();
        return Ok(());
    }
    entry
        .set_password(trimmed)
        .map_err(|e| ScratError::Keyring(e.to_string()))?;
    Ok(())
}

pub fn get_api_key(provider_id: &str) -> ScratResult<Option<String>> {
    let entry = Entry::new(KEYRING_SERVICE, provider_id)
        .map_err(|e| ScratError::Keyring(e.to_string()))?;
    match entry.get_password() {
        Ok(val) => {
            if val.trim().is_empty() {
                Ok(None)
            } else {
                Ok(Some(val))
            }
        }
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(ScratError::Keyring(e.to_string())),
    }
}

pub fn delete_api_key(provider_id: &str) -> ScratResult<()> {
    let entry = Entry::new(KEYRING_SERVICE, provider_id)
        .map_err(|e| ScratError::Keyring(e.to_string()))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(ScratError::Keyring(e.to_string())),
    }
}

pub fn has_api_key(provider_id: &str) -> bool {
    matches!(get_api_key(provider_id), Ok(Some(_)))
}

#[cfg(test)]
mod tests {
    use super::{delete_api_key, get_api_key, has_api_key, set_api_key};

    const TEST_ID: &str = "__scrat_unit_test_provider__";

    struct CleanupGuard;
    impl Drop for CleanupGuard {
        fn drop(&mut self) {
            let _ = delete_api_key(TEST_ID);
        }
    }

    #[test]
    fn keyring_round_trip_and_cleanup() {
        #[cfg(target_os = "linux")]
        if std::env::var("DBUS_SESSION_BUS_ADDRESS").is_err() {
            return;
        }

        let _guard = CleanupGuard;
        let _ = delete_api_key(TEST_ID);

        set_api_key(TEST_ID, "sk-scrat-test-value-123").expect("set_api_key should succeed");
        assert!(has_api_key(TEST_ID));
        assert_eq!(
            get_api_key(TEST_ID).expect("get_api_key should succeed"),
            Some("sk-scrat-test-value-123".to_string())
        );

        delete_api_key(TEST_ID).expect("delete_api_key should succeed");
        assert!(!has_api_key(TEST_ID));
        assert_eq!(
            get_api_key(TEST_ID).expect("get_api_key after delete should succeed"),
            None
        );
    }
}
