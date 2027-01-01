//! Generated bindings owned by the GraphQL `Changeset` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "A comparison between two directories representing changes that can be applied."]
#[derive(Clone)]
pub struct Changeset {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
#[doc = "Owned optional arguments for GraphQL operation `Changeset.filter`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ChangesetFilterOpts {
    #[doc = "Exclude changes at paths matching these patterns.\n\n`None` omits GraphQL field `exclude` and preserves engine default `List(\\[\\])`."]
    pub exclude: Option<Vec<String>>,
    #[doc = "Only include changes at paths matching these patterns. Empty includes all paths.\n\n`None` omits GraphQL field `include` and preserves engine default `List(\\[\\])`."]
    pub include: Option<Vec<String>>,
}
impl ChangesetFilterOpts {
    #[doc = "Sets GraphQL argument `exclude` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_exclude(mut self, value: Vec<impl Into<String>>) -> Self {
        self.exclude = Some(value.into_iter().map(Into::into).collect());
        self
    }
    #[doc = "Sets GraphQL argument `include` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_include(mut self, value: Vec<impl Into<String>>) -> Self {
        self.include = Some(value.into_iter().map(Into::into).collect());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Changeset.withChangeset`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ChangesetWithChangesetOpts {
    #[doc = "What to do on a merge conflict\n\n`None` omits GraphQL field `onConflict` and preserves engine default `Enum(SchemaName(\"FAIL\"))`."]
    pub on_conflict: Option<super::ChangesetMergeConflict>,
}
impl ChangesetWithChangesetOpts {
    #[doc = "Sets GraphQL argument `onConflict` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_on_conflict(mut self, value: super::ChangesetMergeConflict) -> Self {
        self.on_conflict = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Changeset.withChangesets`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ChangesetWithChangesetsOpts {
    #[doc = "What to do on a merge conflict\n\n`None` omits GraphQL field `onConflict` and preserves engine default `Enum(SchemaName(\"FAIL\"))`."]
    pub on_conflict: Option<super::ChangesetsMergeConflict>,
}
impl ChangesetWithChangesetsOpts {
    #[doc = "Sets GraphQL argument `onConflict` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_on_conflict(mut self, value: super::ChangesetsMergeConflict) -> Self {
        self.on_conflict = Some(value);
        self
    }
}
impl crate::IntoID<crate::Id> for Changeset {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for Changeset {
    fn graphql_type() -> &'static str {
        "Changeset"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<Changeset> for crate::IdInput<Changeset> {
    fn from(value: Changeset) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Changeset> for crate::IdInput<super::ExportableClient> {
    fn from(value: Changeset) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Changeset> for crate::IdInput<super::NodeClient> {
    fn from(value: Changeset) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Changeset> for crate::IdInput<super::SyncerClient> {
    fn from(value: Changeset) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl Changeset {
    #[doc = "Files and directories that were added in the newer directory.\n\nSelects GraphQL field `addedPaths` on `Changeset`."]
    pub async fn added_paths(&self) -> Result<Vec<String>, crate::QueryError> {
        let query = self.selection.select("addedPaths");
        query.execute(&self.session).await
    }
    #[doc = "The newer/upper snapshot.\n\nSelects GraphQL field `after` on `Changeset`."]
    #[must_use]
    pub fn after(&self) -> super::Directory {
        let query = self.selection.select("after");
        super::Directory {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Return a Git-compatible patch of the changes\n\nSelects GraphQL field `asPatch` on `Changeset`."]
    #[must_use]
    pub fn as_patch(&self) -> super::File {
        let query = self.selection.select("asPatch");
        super::File {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The older/lower snapshot to compare against.\n\nSelects GraphQL field `before` on `Changeset`."]
    #[must_use]
    pub fn before(&self) -> super::Directory {
        let query = self.selection.select("before");
        super::Directory {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Structured per-path diff statistics (kind and line counts) for this changeset.\n\nSelects GraphQL field `diffStats` on `Changeset`."]
    pub async fn diff_stats(&self) -> Result<Vec<super::DiffStat>, crate::QueryError> {
        let query = self.selection.select("diffStats");
        let query = query.select("id");
        query
            .execute_reentry::<super::DiffStat, Vec<crate::Id>>(&self.session, "DiffStat")
            .await
    }
    #[doc = "Applies the diff represented by this changeset to a path on the host.\n\nSelects GraphQL field `export` on `Changeset`."]
    pub async fn export(&self, path: impl Into<String>) -> Result<String, crate::QueryError> {
        let query = self.selection.select("export");
        let query = query.arg("path", path.into());
        query.execute(&self.session).await
    }
    #[doc = "Select changes matching the supplied glob patterns, preserving their original baseline.\n\nIncludes additions, modifications, and deletions. Selecting only one side of a rename yields an addition or deletion.\n\nSelects GraphQL field `filter` on `Changeset`."]
    #[must_use]
    pub fn filter(&self) -> super::Changeset {
        let query = self.selection.select("filter");
        super::Changeset {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `filter` with a borrowed, reusable `ChangesetFilterOpts` value."]
    #[must_use]
    pub fn filter_opts(&self, opts: &ChangesetFilterOpts) -> super::Changeset {
        let query = self.selection.select("filter");
        let query = if let Some(value) = &opts.exclude {
            query.arg("exclude", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.include {
            query.arg("include", value)
        } else {
            query
        };
        super::Changeset {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "A unique identifier for this Changeset.\n\nSelects GraphQL field `id` on `Changeset`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Returns true if the changeset is empty (i.e. there are no changes).\n\nSelects GraphQL field `isEmpty` on `Changeset`."]
    pub async fn is_empty(&self) -> Result<bool, crate::QueryError> {
        let query = self.selection.select("isEmpty");
        query.execute(&self.session).await
    }
    #[doc = "Return a snapshot containing only the created and modified files\n\nSelects GraphQL field `layer` on `Changeset`."]
    #[must_use]
    pub fn layer(&self) -> super::Directory {
        let query = self.selection.select("layer");
        super::Directory {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Files and directories that existed before and were updated in the newer directory.\n\nSelects GraphQL field `modifiedPaths` on `Changeset`."]
    pub async fn modified_paths(&self) -> Result<Vec<String>, crate::QueryError> {
        let query = self.selection.select("modifiedPaths");
        query.execute(&self.session).await
    }
    #[doc = "Files and directories that were removed. Directories are indicated by a trailing slash, and their child paths are not included.\n\nSelects GraphQL field `removedPaths` on `Changeset`."]
    pub async fn removed_paths(&self) -> Result<Vec<String>, crate::QueryError> {
        let query = self.selection.select("removedPaths");
        query.execute(&self.session).await
    }
    #[doc = "Force evaluation in the engine.\n\nSelects GraphQL field `sync` on `Changeset`."]
    pub async fn sync(&self) -> Result<super::Changeset, crate::QueryError> {
        let query = self.selection.select("sync");
        let id: crate::Id = query.execute(&self.session).await?;
        Ok(crate::query::reenter::<super::Changeset>(
            &self.session,
            id,
            "Changeset",
        ))
    }
    #[doc = "Add changes to an existing changeset\n\nBy default the operation will fail in case of conflicts, for instance a file modified in both changesets. The behavior can be adjusted using onConflict argument\n\nSelects GraphQL field `withChangeset` on `Changeset`."]
    #[must_use]
    pub fn with_changeset(
        &self,
        changes: impl Into<crate::IdInput<super::Changeset>>,
    ) -> super::Changeset {
        let query = self.selection.select("withChangeset");
        let query = query.arg_id_input("changes", changes.into());
        super::Changeset {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `withChangeset` with a borrowed, reusable `ChangesetWithChangesetOpts` value."]
    #[must_use]
    pub fn with_changeset_opts(
        &self,
        changes: impl Into<crate::IdInput<super::Changeset>>,
        opts: &ChangesetWithChangesetOpts,
    ) -> super::Changeset {
        let query = self.selection.select("withChangeset");
        let query = query.arg_id_input("changes", changes.into());
        let query = if let Some(value) = &opts.on_conflict {
            query.arg("onConflict", value)
        } else {
            query
        };
        super::Changeset {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Add changes from multiple changesets, merging each one in turn\n\nThis is more efficient than chaining multiple withChangeset calls when merging many changesets.\n\nThe merge follows renames: a file that one changeset renames and another edits is merged at its new path.\n\nOnly FAIL and FAIL_EARLY conflict strategies are supported.\n\nSelects GraphQL field `withChangesets` on `Changeset`."]
    #[must_use]
    pub fn with_changesets(
        &self,
        changes: Vec<crate::IdInput<super::Changeset>>,
    ) -> super::Changeset {
        let query = self.selection.select("withChangesets");
        let query = query.arg_id_input("changes", changes);
        super::Changeset {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `withChangesets` with a borrowed, reusable `ChangesetWithChangesetsOpts` value."]
    #[must_use]
    pub fn with_changesets_opts(
        &self,
        changes: Vec<crate::IdInput<super::Changeset>>,
        opts: &ChangesetWithChangesetsOpts,
    ) -> super::Changeset {
        let query = self.selection.select("withChangesets");
        let query = query.arg_id_input("changes", changes);
        let query = if let Some(value) = &opts.on_conflict {
            query.arg("onConflict", value)
        } else {
            query
        };
        super::Changeset {
            session: self.session.clone(),
            selection: query,
        }
    }
}
impl super::Exportable for Changeset {
    fn export(
        &self,
        path: impl Into<String> + Send,
    ) -> impl core::future::Future<Output = Result<String, crate::QueryError>> + Send {
        let query = self.selection.select("export");
        let query = query.arg("path", path.into());
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
impl super::Node for Changeset {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
impl super::Syncer for Changeset {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
    fn sync(
        &self,
    ) -> impl core::future::Future<Output = Result<super::SyncerClient, crate::QueryError>> + Send
    {
        let query = self.selection.select("sync");
        let session = self.session.clone();
        async move {
            let id: crate::Id = query.execute(&session).await?;
            Ok(crate::query::reenter::<super::SyncerClient>(
                &session, id, "Syncer",
            ))
        }
    }
}
