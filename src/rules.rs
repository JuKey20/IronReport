use laravel::validation::{Field, RuleError, ValidationRule};

use crate::services::engine::{PdfCompliance, TemplateStore};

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

pub struct PdfStandardRule;

impl ValidationRule for PdfStandardRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value else {
            return Ok(());
        };

        if value.is_null() {
            return Ok(());
        }

        match value.as_str().and_then(PdfCompliance::parse) {
            Some(_) => Ok(()),
            None => Err(field.reject("The :attribute field must be one of: standard, pdf-a-2b, pdf-a-3b.")),
        }
    }
}
