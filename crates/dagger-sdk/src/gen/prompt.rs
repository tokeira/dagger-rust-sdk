//! Generated bindings owned by the GraphQL `Prompt` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "A question for the user, answered in the terminal of the client running the session.\n\nSelect the kind of answer wanted to ask it: each selection asks, unless the answer is remembered."]
#[derive(Clone)]
pub struct Prompt {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
#[doc = "Owned optional arguments for GraphQL operation `Prompt.boolean`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PromptBooleanOpts {
    #[doc = "The answer selected to begin with, and the answer when nobody can be asked (the client is not interactive).\n\n`None` omits GraphQL field `default` and preserves engine default `Boolean(false)`."]
    pub default: Option<bool>,
}
impl PromptBooleanOpts {
    #[doc = "Sets GraphQL argument `default` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_default(mut self, value: bool) -> Self {
        self.default = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Prompt.choice`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PromptChoiceOpts {
    #[doc = "Let the user attach notes to their answer.\n\n`None` omits GraphQL field `allowNotes` and preserves engine default `Boolean(false)`."]
    pub allow_notes: Option<bool>,
    #[doc = "Let the user answer in their own words instead of making a choice.\n\n`None` omits GraphQL field `allowOther` and preserves engine default `Boolean(false)`."]
    pub allow_other: Option<bool>,
}
impl PromptChoiceOpts {
    #[doc = "Sets GraphQL argument `allowNotes` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_allow_notes(mut self, value: bool) -> Self {
        self.allow_notes = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `allowOther` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_allow_other(mut self, value: bool) -> Self {
        self.allow_other = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Prompt.secret`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PromptSecretOpts {
    #[doc = "Accept several lines.\n\n`None` omits GraphQL field `multiline` and preserves engine default `Boolean(false)`."]
    pub multiline: Option<bool>,
}
impl PromptSecretOpts {
    #[doc = "Sets GraphQL argument `multiline` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_multiline(mut self, value: bool) -> Self {
        self.multiline = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Prompt.string`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PromptStringOpts {
    #[doc = "The text the answer starts with, and the answer when nobody can be asked (the client is not interactive).\n\n`None` omits GraphQL field `default` and preserves engine default `String(\"\")`."]
    pub default: Option<String>,
    #[doc = "Accept several lines.\n\n`None` omits GraphQL field `multiline` and preserves engine default `Boolean(false)`."]
    pub multiline: Option<bool>,
}
impl PromptStringOpts {
    #[doc = "Sets GraphQL argument `default` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_default(mut self, value: impl Into<String>) -> Self {
        self.default = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `multiline` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_multiline(mut self, value: bool) -> Self {
        self.multiline = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Prompt.withChoice`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PromptWithChoiceOpts {
    #[doc = "What choosing it means, shown beneath the label.\n\n`None` omits GraphQL field `description` and preserves engine default `String(\"\")`."]
    pub description: Option<String>,
    #[doc = "Recommend this choice, which is marked so and selected to begin with. At most one choice is recommended.\n\nIt is the answer when nobody can be asked (the client is not interactive).\n\n`None` omits GraphQL field `recommended` and preserves engine default `Boolean(false)`."]
    pub recommended: Option<bool>,
}
impl PromptWithChoiceOpts {
    #[doc = "Sets GraphQL argument `description` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `recommended` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_recommended(mut self, value: bool) -> Self {
        self.recommended = Some(value);
        self
    }
}
impl crate::IntoID<crate::Id> for Prompt {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for Prompt {
    fn graphql_type() -> &'static str {
        "Prompt"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<Prompt> for crate::IdInput<Prompt> {
    fn from(value: Prompt) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Prompt> for crate::IdInput<super::NodeClient> {
    fn from(value: Prompt) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl Prompt {
    #[doc = "Ask for a yes or no answer.\n\nSelects GraphQL field `boolean` on `Prompt`.\n\n**Experimental:** Prompt APIs are likely to change."]
    pub async fn boolean(&self) -> Result<bool, crate::QueryError> {
        let query = self.selection.select("boolean");
        query.execute(&self.session).await
    }
    #[doc = "Executes GraphQL operation `boolean` with a borrowed, reusable `PromptBooleanOpts` value.\n\n**Experimental:** Prompt APIs are likely to change."]
    pub async fn boolean_opts(&self, opts: &PromptBooleanOpts) -> Result<bool, crate::QueryError> {
        let query = self.selection.select("boolean");
        let query = if let Some(value) = &opts.default {
            query.arg("default", value)
        } else {
            query
        };
        query.execute(&self.session).await
    }
    #[doc = "Ask for one of the choices offered with withChoice; at least two are needed.\n\nThe answers are remembered per set of choices: another set of choices is another question.\n\nWhen nobody can be asked (the client is not interactive), the recommended choice is the answer; without one, this is an error.\n\nSelects GraphQL field `choice` on `Prompt`.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn choice(&self) -> super::PromptAnswer {
        let query = self.selection.select("choice");
        super::PromptAnswer {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `choice` with a borrowed, reusable `PromptChoiceOpts` value.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn choice_opts(&self, opts: &PromptChoiceOpts) -> super::PromptAnswer {
        let query = self.selection.select("choice");
        let query = if let Some(value) = &opts.allow_notes {
            query.arg("allowNotes", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.allow_other {
            query.arg("allowOther", value)
        } else {
            query
        };
        super::PromptAnswer {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "A unique identifier for this Prompt.\n\nSelects GraphQL field `id` on `Prompt`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Ask for a secret value, masking the user's input.\n\nThe answer is never remembered beyond the session. When nobody can be asked (the client is not interactive), this is an error.\n\nSelects GraphQL field `secret` on `Prompt`.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn secret(&self) -> super::Secret {
        let query = self.selection.select("secret");
        super::Secret {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `secret` with a borrowed, reusable `PromptSecretOpts` value.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn secret_opts(&self, opts: &PromptSecretOpts) -> super::Secret {
        let query = self.selection.select("secret");
        let query = if let Some(value) = &opts.multiline {
            query.arg("multiline", value)
        } else {
            query
        };
        super::Secret {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Ask for a text answer.\n\nSelects GraphQL field `string` on `Prompt`.\n\n**Experimental:** Prompt APIs are likely to change."]
    pub async fn string(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("string");
        query.execute(&self.session).await
    }
    #[doc = "Executes GraphQL operation `string` with a borrowed, reusable `PromptStringOpts` value.\n\n**Experimental:** Prompt APIs are likely to change."]
    pub async fn string_opts(&self, opts: &PromptStringOpts) -> Result<String, crate::QueryError> {
        let query = self.selection.select("string");
        let query = if let Some(value) = &opts.default {
            query.arg("default", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.multiline {
            query.arg("multiline", value)
        } else {
            query
        };
        query.execute(&self.session).await
    }
    #[doc = "Offer one more choice to answer with, after those already offered.\n\nThe choices are only asked for by choice: the other kinds of answer take none.\n\nSelects GraphQL field `withChoice` on `Prompt`.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn with_choice(&self, id: impl Into<String>, label: impl Into<String>) -> super::Prompt {
        let query = self.selection.select("withChoice");
        let query = query.arg("id", id.into());
        let query = query.arg("label", label.into());
        super::Prompt {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `withChoice` with a borrowed, reusable `PromptWithChoiceOpts` value.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn with_choice_opts(
        &self,
        id: impl Into<String>,
        label: impl Into<String>,
        opts: &PromptWithChoiceOpts,
    ) -> super::Prompt {
        let query = self.selection.select("withChoice");
        let query = if let Some(value) = &opts.description {
            query.arg("description", value)
        } else {
            query
        };
        let query = query.arg("id", id.into());
        let query = query.arg("label", label.into());
        let query = if let Some(value) = &opts.recommended {
            query.arg("recommended", value)
        } else {
            query
        };
        super::Prompt {
            session: self.session.clone(),
            selection: query,
        }
    }
}
impl super::Node for Prompt {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
