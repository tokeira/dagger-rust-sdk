//! Generated bindings owned by the GraphQL `LLMMessage` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "A single message in an LLM conversation."]
#[derive(Clone)]
pub struct LlmMessage {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for LlmMessage {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for LlmMessage {
    fn graphql_type() -> &'static str {
        "LLMMessage"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<LlmMessage> for crate::IdInput<LlmMessage> {
    fn from(value: LlmMessage) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<LlmMessage> for crate::IdInput<super::NodeClient> {
    fn from(value: LlmMessage) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl LlmMessage {
    #[doc = "Whether this message has been replaced by a summary and is no longer in the active context.\n\nSelects GraphQL field `compacted` on `LLMMessage`."]
    pub async fn compacted(&self) -> Result<bool, crate::QueryError> {
        let query = self.selection.select("compacted");
        query.execute(&self.session).await
    }
    #[doc = "The message's content blocks, in the order the model produced them.\n\nSelects GraphQL field `content` on `LLMMessage`."]
    pub async fn content(&self) -> Result<Vec<super::LlmContentBlock>, crate::QueryError> {
        let query = self.selection.select("content");
        let query = query.select("id");
        query
            .execute_reentry::<super::LlmContentBlock, Vec<crate::Id>>(
                &self.session,
                "LLMContentBlock",
            )
            .await
    }
    #[doc = "A unique identifier for this LLMMessage.\n\nSelects GraphQL field `id` on `LLMMessage`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Who put this message on the record, when it arrived through an agent mailbox.\n\nNull for the user's own prompts and for everything the model or tools produced.\n\nSelects GraphQL field `origin` on `LLMMessage`.\n\n**Experimental:** Agent APIs are likely to change."]
    pub async fn origin(&self) -> Result<Option<super::LlmMessageOrigin>, crate::QueryError> {
        let query = self.selection.select("origin");
        let query = query.select("id");
        query
            .execute_reentry::<super::LlmMessageOrigin, Option<crate::Id>>(
                &self.session,
                "LLMMessageOrigin",
            )
            .await
    }
    #[doc = "The role that produced this message.\n\nSelects GraphQL field `role` on `LLMMessage`."]
    pub async fn role(&self) -> Result<super::LlmMessageRole, crate::QueryError> {
        let query = self.selection.select("role");
        query.execute(&self.session).await
    }
    #[doc = "Token usage reported by the provider for the API call that produced this response or summary; otherwise zero.\n\nFor a summary this is what generating it cost, including the conversation sent to the model, not the length of its text. A summary supplied with withCompactionSummary cost nothing.\n\nSelects GraphQL field `tokenUsage` on `LLMMessage`."]
    #[must_use]
    pub fn token_usage(&self) -> super::LlmTokenUsage {
        let query = self.selection.select("tokenUsage");
        super::LlmTokenUsage {
            session: self.session.clone(),
            selection: query,
        }
    }
}
impl super::Node for LlmMessage {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
