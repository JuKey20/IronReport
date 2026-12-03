use laravel::validation::{Field, RuleError, ValidationRule};

use crate::services::engine::TemplateStore;

pub struct TemplateId;

impl ValidationRule for TemplateId {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if TemplateStore::validate_template_id(value).is_ok() => Ok(()),
            _ => Err(field
                .reject("The :attribute field may only contain lowercase letters, numbers, hyphens, and underscores.")),
        }
    }
}
