use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommitterIdentity {
    name: String,
    email: String,
}

impl CommitterIdentity {
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        let trimmed = value.trim();
        let Some(without_closing_bracket) = trimmed.strip_suffix('>') else {
            return Err("must use `Name <email>` format".to_string());
        };
        let Some((name, email)) = without_closing_bracket.rsplit_once('<') else {
            return Err("must use `Name <email>` format".to_string());
        };

        let name = name.trim();
        if name.is_empty() {
            return Err("name must not be empty".to_string());
        }

        let email = email.trim();
        if email.is_empty() {
            return Err("email must not be empty".to_string());
        }

        if name.contains('<') || name.contains('>') || email.contains('<') || email.contains('>') {
            return Err("must use `Name <email>` format".to_string());
        }

        Ok(Self {
            name: name.to_string(),
            email: email.to_string(),
        })
    }

    pub(crate) fn committer_env(&self) -> HashMap<String, String> {
        HashMap::from([
            ("GIT_COMMITTER_NAME".to_string(), self.name.clone()),
            ("GIT_COMMITTER_EMAIL".to_string(), self.email.clone()),
        ])
    }
}

impl fmt::Display for CommitterIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} <{}>", self.name, self.email)
    }
}

#[cfg(test)]
#[path = "commit_committer_tests.rs"]
mod tests;
