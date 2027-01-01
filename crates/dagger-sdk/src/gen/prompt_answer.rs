//! Generated bindings owned by the GraphQL `PromptAnswer` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "The user's answer to a question with choices."]
#[derive(Clone)]
pub struct PromptAnswer {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for PromptAnswer {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for PromptAnswer {
    fn graphql_type() -> &'static str {
        "PromptAnswer"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<PromptAnswer> for crate::IdInput<PromptAnswer> {
    fn from(value: PromptAnswer) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<PromptAnswer> for crate::IdInput<super::NodeClient> {
    fn from(value: PromptAnswer) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl PromptAnswer {
    #[doc = "The ID of the choice made, or an empty string when the user answered in their own words (other).\n\nSelects GraphQL field `choice` on `PromptAnswer`.\n\n**Experimental:** Prompt APIs are likely to change."]
    pub async fn choice(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("choice");
        query.execute(&self.session).await
    }
    #[doc = "A unique identifier for this PromptAnswer.\n\nSelects GraphQL field `id` on `PromptAnswer`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Notes the user attached to their answer; may be empty.\n\nSelects GraphQL field `notes` on `PromptAnswer`.\n\n**Experimental:** Prompt APIs are likely to change."]
    pub async fn notes(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("notes");
        query.execute(&self.session).await
    }
    #[doc = "The user's answer in their own words, instead of a choice; an empty string when they made one.\n\nSelects GraphQL field `other` on `PromptAnswer`.\n\n**Experimental:** Prompt APIs are likely to change."]
    pub async fn other(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("other");
        query.execute(&self.session).await
    }
}
impl super::Node for PromptAnswer {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
