use crate::error::AppError;

const SERVICE: &str = "swagger-local-workbench";

pub fn set_secret(reference: &str, secret: &str) -> Result<(), AppError> {
    validate_reference(reference)?;
    if secret.is_empty() { return Err(AppError::InvalidInput("credential secret cannot be empty".into())); }
    let entry = keyring::Entry::new(SERVICE, reference).map_err(|error| AppError::Credential(error.to_string()))?;
    entry.set_password(secret).map_err(|error| AppError::Credential(error.to_string()))?;
    Ok(())
}

pub fn get_secret(reference: &str) -> Result<String, AppError> {
    validate_reference(reference)?;
    let entry = keyring::Entry::new(SERVICE, reference).map_err(|error| AppError::Credential(error.to_string()))?;
    entry.get_password().map_err(|error| AppError::Credential(error.to_string()))
}

pub fn delete_secret(reference: &str) -> Result<(), AppError> {
    validate_reference(reference)?;
    let entry = keyring::Entry::new(SERVICE, reference).map_err(|error| AppError::Credential(error.to_string()))?;
    entry.delete_credential().map_err(|error| AppError::Credential(error.to_string()))?;
    Ok(())
}

fn validate_reference(reference: &str) -> Result<(), AppError> {
    if reference.trim().is_empty() || reference.len() > 128 || reference.chars().any(|character| character.is_control()) {
        return Err(AppError::InvalidInput("credential reference must be 1-128 printable characters".into()));
    }
    Ok(())
}

