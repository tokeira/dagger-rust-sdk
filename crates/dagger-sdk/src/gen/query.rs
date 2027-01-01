//! Generated bindings owned by the GraphQL `Query` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "The root of the DAG."]
#[derive(Clone)]
pub struct Query {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
#[doc = "Owned optional arguments for GraphQL operation `Query.blob`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryBlobOpts {
    #[doc = "Permissions of the new file. Example: 0600\n\n`None` omits GraphQL field `permissions` and preserves engine default `Int(420)`."]
    pub permissions: Option<i64>,
}
impl QueryBlobOpts {
    #[doc = "Sets GraphQL argument `permissions` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_permissions(mut self, value: i64) -> Self {
        self.permissions = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.cacheVolume`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryCacheVolumeOpts {
    #[doc = "Identifier of the directory to use as the cache volume's root.\n\n`None` omits GraphQL field `source`."]
    pub source: Option<crate::IdInput<super::Directory>>,
    #[doc = "Sharing mode of the cache volume.\n\n`None` omits GraphQL field `sharing` and preserves engine default `Enum(SchemaName(\"SHARED\"))`."]
    pub sharing: Option<super::CacheSharingMode>,
    #[doc = "A user:group to set for the cache volume root.\n\nThe user and group can either be an ID (1000:1000) or a name (foo:bar).\n\nIf the group is omitted, it defaults to the same as the user.\n\n`None` omits GraphQL field `owner` and preserves engine default `String(\"\")`."]
    pub owner: Option<String>,
    #[doc = "Whether a file of one copy of this volume may be added to a copy that lacks it.\n\nWhen Dagger Cloud starts a check on a new engine, it fills the volume from the copies that earlier runs saved. If this is true and several copies are available, as when a check was split over several engines, the volume gets the files of all of them. A file that several copies have stays as the first copy has it.\n\nSet it for volumes whose files stand alone: downloads, and caches that store each entry under a hash.\n\nDo not set it for volumes whose files have to match each other, such as the incremental build state of tsc.\n\nIt is part of the volume's identity, as sharing and owner are: the volume with this set and the volume with the same key without it are two volumes. Adding it to a volume that has been used starts a new, empty volume.\n\n`None` omits GraphQL field `mergeable` and preserves engine default `Boolean(false)`."]
    pub mergeable: Option<bool>,
}
impl QueryCacheVolumeOpts {
    #[doc = "Sets GraphQL argument `source` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_source(mut self, value: crate::IdInput<super::Directory>) -> Self {
        self.source = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `sharing` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_sharing(mut self, value: super::CacheSharingMode) -> Self {
        self.sharing = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `owner` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_owner(mut self, value: impl Into<String>) -> Self {
        self.owner = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `mergeable` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_mergeable(mut self, value: bool) -> Self {
        self.mergeable = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.container`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryContainerOpts {
    #[doc = "Platform to initialize the container with. Defaults to the native platform of the current engine\n\n`None` omits GraphQL field `platform`."]
    pub platform: Option<crate::Platform>,
}
impl QueryContainerOpts {
    #[doc = "Sets GraphQL argument `platform` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_platform(mut self, value: crate::Platform) -> Self {
        self.platform = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.currentTypeDefs`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryCurrentTypeDefsOpts {
    #[doc = "Return the full referenced typedef closure instead of only top-level served typedefs.\n\n`None` omits GraphQL field `returnAllTypes` and preserves engine default `Boolean(false)`."]
    pub return_all_types: Option<bool>,
    #[doc = "Strip core API functions from the Query type, leaving only module-sourced functions (constructors, workspace main proxies, etc.).\n\nCore types (Container, Directory, etc.) are kept so return types and method chaining still work.\n\n`None` omits GraphQL field `hideCore`."]
    pub hide_core: Option<bool>,
}
impl QueryCurrentTypeDefsOpts {
    #[doc = "Sets GraphQL argument `returnAllTypes` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_return_all_types(mut self, value: bool) -> Self {
        self.return_all_types = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `hideCore` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_hide_core(mut self, value: bool) -> Self {
        self.hide_core = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.engineVolume`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryEngineVolumeOpts {
    #[doc = "Optional existing subdirectory within the volume payload to mount.\n\n`None` omits GraphQL field `subdir`."]
    pub subdir: Option<String>,
}
impl QueryEngineVolumeOpts {
    #[doc = "Sets GraphQL argument `subdir` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_subdir(mut self, value: impl Into<String>) -> Self {
        self.subdir = Some(value.into());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.envFile`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryEnvFileOpts {
    #[doc = "Replace \"${VAR}\" or \"$VAR\" with the value of other vars\n\n`None` omits GraphQL field `expand`.\n\n**Deprecated:** Variable expansion is now enabled by default"]
    pub expand: Option<bool>,
}
impl QueryEnvFileOpts {
    #[doc = "Sets GraphQL argument `expand` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_expand(mut self, value: bool) -> Self {
        self.expand = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.file`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryFileOpts {
    #[doc = "Permissions of the new file. Example: 0600\n\n`None` omits GraphQL field `permissions` and preserves engine default `Int(420)`."]
    pub permissions: Option<i64>,
}
impl QueryFileOpts {
    #[doc = "Sets GraphQL argument `permissions` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_permissions(mut self, value: i64) -> Self {
        self.permissions = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.git`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryGitOpts {
    #[doc = "DEPRECATED: Set to true to keep .git directory.\n\n`None` omits GraphQL field `keepGitDir` and preserves engine default `Boolean(true)`.\n\n**Deprecated:** Set to true to keep .git directory."]
    pub keep_git_dir: Option<bool>,
    #[doc = "Set SSH known hosts\n\n`None` omits GraphQL field `sshKnownHosts` and preserves engine default `String(\"\")`."]
    pub ssh_known_hosts: Option<String>,
    #[doc = "Set SSH auth socket\n\n`None` omits GraphQL field `sshAuthSocket`."]
    pub ssh_auth_socket: Option<crate::IdInput<super::Socket>>,
    #[doc = "Username used to populate the password during basic HTTP Authorization\n\n`None` omits GraphQL field `httpAuthUsername` and preserves engine default `String(\"\")`."]
    pub http_auth_username: Option<String>,
    #[doc = "Secret used to populate the password during basic HTTP Authorization\n\n`None` omits GraphQL field `httpAuthToken`."]
    pub http_auth_token: Option<crate::IdInput<super::Secret>>,
    #[doc = "Secret used to populate the Authorization HTTP header\n\n`None` omits GraphQL field `httpAuthHeader`."]
    pub http_auth_header: Option<crate::IdInput<super::Secret>>,
    #[doc = "A service which must be started before the repo is fetched.\n\n`None` omits GraphQL field `experimentalServiceHost`."]
    pub experimental_service_host: Option<crate::IdInput<super::Service>>,
    #[doc = "Ask this provider for HTTP credentials for this remote. Cannot be combined with other authentication options.\n\n`None` omits GraphQL field `httpAuthProvider`."]
    pub http_auth_provider: Option<crate::IdInput<super::GitHttpAuthProvider>>,
}
impl QueryGitOpts {
    #[doc = "Sets GraphQL argument `keepGitDir` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_keep_git_dir(mut self, value: bool) -> Self {
        self.keep_git_dir = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `sshKnownHosts` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_ssh_known_hosts(mut self, value: impl Into<String>) -> Self {
        self.ssh_known_hosts = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `sshAuthSocket` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_ssh_auth_socket(mut self, value: crate::IdInput<super::Socket>) -> Self {
        self.ssh_auth_socket = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `httpAuthUsername` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_http_auth_username(mut self, value: impl Into<String>) -> Self {
        self.http_auth_username = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `httpAuthToken` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_http_auth_token(mut self, value: crate::IdInput<super::Secret>) -> Self {
        self.http_auth_token = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `httpAuthHeader` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_http_auth_header(mut self, value: crate::IdInput<super::Secret>) -> Self {
        self.http_auth_header = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `experimentalServiceHost` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_experimental_service_host(mut self, value: crate::IdInput<super::Service>) -> Self {
        self.experimental_service_host = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `httpAuthProvider` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_http_auth_provider(
        mut self,
        value: crate::IdInput<super::GitHttpAuthProvider>,
    ) -> Self {
        self.http_auth_provider = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.http`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryHttpOpts {
    #[doc = "File name to use for the file. Defaults to the last part of the URL.\n\n`None` omits GraphQL field `name`."]
    pub name: Option<String>,
    #[doc = "Permissions to set on the file.\n\n`None` omits GraphQL field `permissions`."]
    pub permissions: Option<i64>,
    #[doc = "Expected digest of the downloaded content (e.g., \"sha256:...\").\n\n`None` omits GraphQL field `checksum`."]
    pub checksum: Option<String>,
    #[doc = "Secret used to populate the Authorization HTTP header\n\n`None` omits GraphQL field `authHeader`."]
    pub auth_header: Option<crate::IdInput<super::Secret>>,
    #[doc = "A service which must be started before the URL is fetched.\n\n`None` omits GraphQL field `experimentalServiceHost`."]
    pub experimental_service_host: Option<crate::IdInput<super::Service>>,
}
impl QueryHttpOpts {
    #[doc = "Sets GraphQL argument `name` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `permissions` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_permissions(mut self, value: i64) -> Self {
        self.permissions = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `checksum` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_checksum(mut self, value: impl Into<String>) -> Self {
        self.checksum = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `authHeader` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_auth_header(mut self, value: crate::IdInput<super::Secret>) -> Self {
        self.auth_header = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `experimentalServiceHost` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_experimental_service_host(mut self, value: crate::IdInput<super::Service>) -> Self {
        self.experimental_service_host = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.llm`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryLlmOpts {
    #[doc = "The model to converse with, e.g. \"claude-sonnet-4-5\" or \"gpt-5.4\". Defaults to the configured default model.\n\n`None` omits GraphQL field `model`."]
    pub model: Option<String>,
    #[doc = "The provider serving the model, e.g. \"openai\". Overrides the provider otherwise inferred from the model name — useful when the name matches no known pattern (e.g. a fine-tune), or matches the wrong one.\n\n`None` omits GraphQL field `provider`."]
    pub provider: Option<String>,
}
impl QueryLlmOpts {
    #[doc = "Sets GraphQL argument `model` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `provider` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_provider(mut self, value: impl Into<String>) -> Self {
        self.provider = Some(value.into());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.moduleSource`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryModuleSourceOpts {
    #[doc = "Version query for a Git module source.\n\n`None` omits GraphQL field `version` and preserves engine default `String(\"\")`."]
    pub version: Option<String>,
    #[doc = "The pinned version of the module source\n\n`None` omits GraphQL field `refPin` and preserves engine default `String(\"\")`."]
    pub ref_pin: Option<String>,
    #[doc = "If true, do not attempt to find a module config file in a parent directory of the provided path. Only relevant for local module sources.\n\n`None` omits GraphQL field `disableFindUp` and preserves engine default `Boolean(false)`."]
    pub disable_find_up: Option<bool>,
    #[doc = "If true, do not error out if the provided ref string is a local path and does not exist yet. Useful when initializing new modules in directories that don't exist yet.\n\n`None` omits GraphQL field `allowNotExists` and preserves engine default `Boolean(false)`."]
    pub allow_not_exists: Option<bool>,
    #[doc = "If set, error out if the ref string is not of the provided requireKind.\n\n`None` omits GraphQL field `requireKind`."]
    pub require_kind: Option<super::ModuleSourceKind>,
}
impl QueryModuleSourceOpts {
    #[doc = "Sets GraphQL argument `version` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `refPin` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_ref_pin(mut self, value: impl Into<String>) -> Self {
        self.ref_pin = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `disableFindUp` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_disable_find_up(mut self, value: bool) -> Self {
        self.disable_find_up = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `allowNotExists` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_allow_not_exists(mut self, value: bool) -> Self {
        self.allow_not_exists = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `requireKind` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_require_kind(mut self, value: super::ModuleSourceKind) -> Self {
        self.require_kind = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.naming`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryNamingOpts {
    #[doc = "The engine version to answer for, e.g. the engine version a module declares. Defaults to the caller's. Normalized as a module's is: a version past the engine's is capped at the engine's own.\n\n`None` omits GraphQL field `version`."]
    pub version: Option<String>,
}
impl QueryNamingOpts {
    #[doc = "Sets GraphQL argument `version` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.prompt`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryPromptOpts {
    #[doc = "Remember answers beyond the session under this key, in the user's configuration (prompt-answers.json in Dagger's configuration directory, where they can be removed), for the asking module only. The user is told so when asked.\n\nOnly modules loaded from git are remembered so; secrets never are.\n\n`None` omits GraphQL field `key`."]
    pub key: Option<String>,
}
impl QueryPromptOpts {
    #[doc = "Sets GraphQL argument `key` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.secret`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuerySecretOpts {
    #[doc = "If set, the given string will be used as the cache key for this secret. This means that any secrets with the same cache key will be considered equivalent in terms of cache lookups, even if they have different URIs or plaintext values.\n\nFor example, two secrets with the same cache key provided as secret env vars to other wise equivalent containers will result in the container withExecs hitting the cache for each other.\n\nIf not set, the cache key for the secret will be derived from its plaintext value as looked up when the secret is constructed.\n\n`None` omits GraphQL field `cacheKey`."]
    pub cache_key: Option<String>,
}
impl QuerySecretOpts {
    #[doc = "Sets GraphQL argument `cacheKey` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_cache_key(mut self, value: impl Into<String>) -> Self {
        self.cache_key = Some(value.into());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.serveModule`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QueryServeModuleOpts {
    #[doc = "The pinned version of a remote module address.\n\n`None` omits GraphQL field `refPin` and preserves engine default `String(\"\")`."]
    pub ref_pin: Option<String>,
}
impl QueryServeModuleOpts {
    #[doc = "Sets GraphQL argument `refPin` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_ref_pin(mut self, value: impl Into<String>) -> Self {
        self.ref_pin = Some(value.into());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Query.sshfsVolume`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuerySshfsVolumeOpts {
    #[doc = "known_hosts material used to verify the remote host key. Required unless insecureSkipHostKeyCheck is true.\n\n`None` omits GraphQL field `knownHosts`."]
    pub known_hosts: Option<crate::IdInput<super::Secret>>,
    #[doc = "Optional cache equivalence key. If set, volumes with the same cacheKey may be considered equivalent for cache lookups, still subject to their resource dependencies.\n\n`None` omits GraphQL field `cacheKey`."]
    pub cache_key: Option<String>,
    #[doc = "Disable SSH host key verification. This is insecure and must be explicitly opted into.\n\n`None` omits GraphQL field `insecureSkipHostKeyCheck` and preserves engine default `Boolean(false)`."]
    pub insecure_skip_host_key_check: Option<bool>,
    #[doc = "Service to use as the SSHFS network endpoint while verifying the original host key.\n\n`None` omits GraphQL field `experimentalServiceHost`."]
    pub experimental_service_host: Option<crate::IdInput<super::Service>>,
    #[doc = "Resolve symlinks on the remote host, so they appear as the files and directories they point to. Without it, absolute symlinks and symlinks containing \"..\" can't be read. With it, creating a symlink in the volume fails.\n\n`None` omits GraphQL field `followSymlinks` and preserves engine default `Boolean(false)`."]
    pub follow_symlinks: Option<bool>,
}
impl QuerySshfsVolumeOpts {
    #[doc = "Sets GraphQL argument `knownHosts` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_known_hosts(mut self, value: crate::IdInput<super::Secret>) -> Self {
        self.known_hosts = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `cacheKey` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_cache_key(mut self, value: impl Into<String>) -> Self {
        self.cache_key = Some(value.into());
        self
    }
    #[doc = "Sets GraphQL argument `insecureSkipHostKeyCheck` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_insecure_skip_host_key_check(mut self, value: bool) -> Self {
        self.insecure_skip_host_key_check = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `experimentalServiceHost` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_experimental_service_host(mut self, value: crate::IdInput<super::Service>) -> Self {
        self.experimental_service_host = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `followSymlinks` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_follow_symlinks(mut self, value: bool) -> Self {
        self.follow_symlinks = Some(value);
        self
    }
}
impl crate::IntoID<crate::Id> for Query {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for Query {
    fn graphql_type() -> &'static str {
        "Query"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<Query> for crate::IdInput<Query> {
    fn from(value: Query) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Query> for crate::IdInput<super::NodeClient> {
    fn from(value: Query) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl Query {
    #[doc = "Resolve external references only.\n\nSelects GraphQL field `address` on `Query`."]
    #[must_use]
    pub fn address(&self, value: impl Into<String>) -> super::Address {
        let query = self.selection.select("address");
        let query = query.arg("value", value.into());
        super::Address {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Look up a live agent by its runtime handle, in this session or any other session of the engine.\n\nThe handle is the capability: any client of the engine that holds an agent's handle may address it, as published on its loop span as dagger.io/agent.id. Fails if the handle names no live agent: one that was never spawned or restored, or whose owning session has ended. An agent of this session is found first; otherwise a handle restored into more than one other session is ambiguous, and refused.\n\nThe agent still lives in, and dies with, the session that spawned it: messages sent from here are consumed by its loop in that session, and traced there. The returned agent stays bound to that one instance; once its session ends, it names no live agent, even if another session restores the same handle. Verbs that exchange session-bound values with an agent of another session (seed, snapshot, reseed, notify across sessions) are not supported yet: read its conversation with messages, transcript, lastReply and tokenUsage instead. Blocking waits across sessions are not checked for deadlock cycles.\n\nUnlike LLM.agent, which reconstructs an agent value without checking it, this is the checked lookup.\n\nSelects GraphQL field `agent` on `Query`.\n\n**Experimental:** Agent APIs are likely to change."]
    #[must_use]
    pub fn agent(&self, handle: impl Into<String>) -> super::Agent {
        let query = self.selection.select("agent");
        let query = query.arg("handle", handle.into());
        super::Agent {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Creates a file from arbitrary binary contents.\n\nSelects GraphQL field `blob` on `Query`."]
    #[must_use]
    pub fn blob(&self, name: impl Into<String>, contents: super::Bytes) -> super::File {
        let query = self.selection.select("blob");
        let query = query.arg("name", name.into());
        let query = query.arg("contents", contents);
        super::File {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `blob` with a borrowed, reusable `QueryBlobOpts` value."]
    #[must_use]
    pub fn blob_opts(
        &self,
        name: impl Into<String>,
        contents: super::Bytes,
        opts: &QueryBlobOpts,
    ) -> super::File {
        let query = self.selection.select("blob");
        let query = query.arg("name", name.into());
        let query = query.arg("contents", contents);
        let query = if let Some(value) = &opts.permissions {
            query.arg("permissions", value)
        } else {
            query
        };
        super::File {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Constructs a cache volume for a given cache key.\n\nSelects GraphQL field `cacheVolume` on `Query`."]
    #[must_use]
    pub fn cache_volume(&self, key: impl Into<String>) -> super::CacheVolume {
        let query = self.selection.select("cacheVolume");
        let query = query.arg("key", key.into());
        super::CacheVolume {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `cacheVolume` with a borrowed, reusable `QueryCacheVolumeOpts` value."]
    #[must_use]
    pub fn cache_volume_opts(
        &self,
        key: impl Into<String>,
        opts: &QueryCacheVolumeOpts,
    ) -> super::CacheVolume {
        let query = self.selection.select("cacheVolume");
        let query = query.arg("key", key.into());
        let query = if let Some(value) = &opts.source {
            query.arg_id_input("source", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.sharing {
            query.arg("sharing", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.owner {
            query.arg("owner", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.mergeable {
            query.arg("mergeable", value)
        } else {
            query
        };
        super::CacheVolume {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Creates an empty changeset\n\nSelects GraphQL field `changeset` on `Query`."]
    #[must_use]
    pub fn changeset(&self) -> super::Changeset {
        let query = self.selection.select("changeset");
        super::Changeset {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Dagger Cloud configuration and state\n\nSelects GraphQL field `cloud` on `Query`."]
    #[must_use]
    pub fn cloud(&self) -> super::Cloud {
        let query = self.selection.select("cloud");
        super::Cloud {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Creates a scratch container, with no image or metadata.\n\nTo pull an image, follow up with the \"from\" function.\n\nSelects GraphQL field `container` on `Query`."]
    #[must_use]
    pub fn container(&self) -> super::Container {
        let query = self.selection.select("container");
        super::Container {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `container` with a borrowed, reusable `QueryContainerOpts` value."]
    #[must_use]
    pub fn container_opts(&self, opts: &QueryContainerOpts) -> super::Container {
        let query = self.selection.select("container");
        let query = if let Some(value) = &opts.platform {
            query.arg("platform", value)
        } else {
            query
        };
        super::Container {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Use a server on this socket to obtain container registry credentials on demand.\n\nSelects GraphQL field `containerRegistryAuthProvider` on `Query`."]
    #[must_use]
    pub fn container_registry_auth_provider(
        &self,
        socket: impl Into<crate::IdInput<super::Socket>>,
    ) -> super::ContainerRegistryAuthProvider {
        let query = self.selection.select("containerRegistryAuthProvider");
        let query = query.arg_id_input("socket", socket.into());
        super::ContainerRegistryAuthProvider {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The FunctionCall context that the SDK caller is currently executing in.\n\nIf the caller is not currently executing in a function, this will return an error.\n\nSelects GraphQL field `currentFunctionCall` on `Query`."]
    #[must_use]
    pub fn current_function_call(&self) -> super::FunctionCall {
        let query = self.selection.select("currentFunctionCall");
        super::FunctionCall {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The module currently being served in the session, if any.\n\nSelects GraphQL field `currentModule` on `Query`."]
    #[must_use]
    pub fn current_module(&self) -> super::CurrentModule {
        let query = self.selection.select("currentModule");
        super::CurrentModule {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The object that received the current module function call, as a Node. Errors when there is no current call, or the call is top-level (e.g. a module constructor).\n\nSelects GraphQL field `currentNode` on `Query`."]
    #[must_use]
    pub fn current_node(&self) -> super::NodeClient {
        let query = self.selection.select("currentNode");
        super::NodeClient {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The current UTC time in RFC3339 format. Never cached.\n\nSelects GraphQL field `currentTimestamp` on `Query`."]
    pub async fn current_timestamp(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("currentTimestamp");
        query.execute(&self.session).await
    }
    #[doc = "The TypeDef representations of the objects currently being served in the session.\n\nSelects GraphQL field `currentTypeDefs` on `Query`."]
    pub async fn current_type_defs(&self) -> Result<Vec<super::TypeDef>, crate::QueryError> {
        let query = self.selection.select("currentTypeDefs");
        let query = query.select("id");
        query
            .execute_reentry::<super::TypeDef, Vec<crate::Id>>(&self.session, "TypeDef")
            .await
    }
    #[doc = "Executes GraphQL operation `currentTypeDefs` with a borrowed, reusable `QueryCurrentTypeDefsOpts` value."]
    pub async fn current_type_defs_opts(
        &self,
        opts: &QueryCurrentTypeDefsOpts,
    ) -> Result<Vec<super::TypeDef>, crate::QueryError> {
        let query = self.selection.select("currentTypeDefs");
        let query = if let Some(value) = &opts.return_all_types {
            query.arg("returnAllTypes", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.hide_core {
            query.arg("hideCore", value)
        } else {
            query
        };
        let query = query.select("id");
        query
            .execute_reentry::<super::TypeDef, Vec<crate::Id>>(&self.session, "TypeDef")
            .await
    }
    #[doc = "Detect and return the current workspace.\n\nSelects GraphQL field `currentWorkspace` on `Query`.\n\n**Experimental:** Highly experimental API extracted from a more ambitious workspace implementation."]
    #[must_use]
    pub fn current_workspace(&self) -> super::Workspace {
        let query = self.selection.select("currentWorkspace");
        super::Workspace {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The default platform of the engine.\n\nSelects GraphQL field `defaultPlatform` on `Query`."]
    pub async fn default_platform(&self) -> Result<crate::Platform, crate::QueryError> {
        let query = self.selection.select("defaultPlatform");
        query.execute(&self.session).await
    }
    #[doc = "Creates an empty directory.\n\nSelects GraphQL field `directory` on `Query`."]
    #[must_use]
    pub fn directory(&self) -> super::Directory {
        let query = self.selection.select("directory");
        super::Directory {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The Dagger engine container configuration and state\n\nSelects GraphQL field `engine` on `Query`."]
    #[must_use]
    pub fn engine(&self) -> super::Engine {
        let query = self.selection.select("engine");
        super::Engine {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Constructs an engine-managed volume backed by operator-provided storage beneath the configured engine state root.\n\nSelects GraphQL field `engineVolume` on `Query`."]
    #[must_use]
    pub fn engine_volume(&self, name: impl Into<String>) -> super::Volume {
        let query = self.selection.select("engineVolume");
        let query = query.arg("name", name.into());
        super::Volume {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `engineVolume` with a borrowed, reusable `QueryEngineVolumeOpts` value."]
    #[must_use]
    pub fn engine_volume_opts(
        &self,
        name: impl Into<String>,
        opts: &QueryEngineVolumeOpts,
    ) -> super::Volume {
        let query = self.selection.select("engineVolume");
        let query = query.arg("name", name.into());
        let query = if let Some(value) = &opts.subdir {
            query.arg("subdir", value)
        } else {
            query
        };
        super::Volume {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Initialize an environment file\n\nSelects GraphQL field `envFile` on `Query`."]
    #[must_use]
    pub fn env_file(&self) -> super::EnvFile {
        let query = self.selection.select("envFile");
        super::EnvFile {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `envFile` with a borrowed, reusable `QueryEnvFileOpts` value."]
    #[must_use]
    pub fn env_file_opts(&self, opts: &QueryEnvFileOpts) -> super::EnvFile {
        let query = self.selection.select("envFile");
        let query = if let Some(value) = &opts.expand {
            query.arg("expand", value)
        } else {
            query
        };
        super::EnvFile {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Create a new error.\n\nSelects GraphQL field `error` on `Query`."]
    #[must_use]
    pub fn error(&self, message: impl Into<String>) -> super::Error {
        let query = self.selection.select("error");
        let query = query.arg("message", message.into());
        super::Error {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Creates a file with the specified contents.\n\nSelects GraphQL field `file` on `Query`."]
    #[must_use]
    pub fn file(&self, name: impl Into<String>, contents: impl Into<String>) -> super::File {
        let query = self.selection.select("file");
        let query = query.arg("name", name.into());
        let query = query.arg("contents", contents.into());
        super::File {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `file` with a borrowed, reusable `QueryFileOpts` value."]
    #[must_use]
    pub fn file_opts(
        &self,
        name: impl Into<String>,
        contents: impl Into<String>,
        opts: &QueryFileOpts,
    ) -> super::File {
        let query = self.selection.select("file");
        let query = query.arg("name", name.into());
        let query = query.arg("contents", contents.into());
        let query = if let Some(value) = &opts.permissions {
            query.arg("permissions", value)
        } else {
            query
        };
        super::File {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Creates a function.\n\nSelects GraphQL field `function` on `Query`."]
    #[must_use]
    pub fn function(
        &self,
        name: impl Into<String>,
        return_type: impl Into<crate::IdInput<super::TypeDef>>,
    ) -> super::Function {
        let query = self.selection.select("function");
        let query = query.arg("name", name.into());
        let query = query.arg_id_input("returnType", return_type.into());
        super::Function {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Create a code generation result, given a directory containing the generated code.\n\nSelects GraphQL field `generatedCode` on `Query`."]
    #[must_use]
    pub fn generated_code(
        &self,
        code: impl Into<crate::IdInput<super::Directory>>,
    ) -> super::GeneratedCode {
        let query = self.selection.select("generatedCode");
        let query = query.arg_id_input("code", code.into());
        super::GeneratedCode {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Queries a Git repository.\n\nSelects GraphQL field `git` on `Query`."]
    #[must_use]
    pub fn git(&self, url: impl Into<String>) -> super::GitRepository {
        let query = self.selection.select("git");
        let query = query.arg("url", url.into());
        super::GitRepository {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `git` with a borrowed, reusable `QueryGitOpts` value."]
    #[must_use]
    pub fn git_opts(&self, url: impl Into<String>, opts: &QueryGitOpts) -> super::GitRepository {
        let query = self.selection.select("git");
        let query = query.arg("url", url.into());
        let query = if let Some(value) = &opts.keep_git_dir {
            query.arg("keepGitDir", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.ssh_known_hosts {
            query.arg("sshKnownHosts", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.ssh_auth_socket {
            query.arg_id_input("sshAuthSocket", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.http_auth_username {
            query.arg("httpAuthUsername", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.http_auth_token {
            query.arg_id_input("httpAuthToken", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.http_auth_header {
            query.arg_id_input("httpAuthHeader", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.experimental_service_host {
            query.arg_id_input("experimentalServiceHost", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.http_auth_provider {
            query.arg_id_input("httpAuthProvider", value.clone())
        } else {
            query
        };
        super::GitRepository {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Use a server on this socket to obtain Git HTTP credentials on demand.\n\nSelects GraphQL field `gitHttpAuthProvider` on `Query`."]
    #[must_use]
    pub fn git_http_auth_provider(
        &self,
        socket: impl Into<crate::IdInput<super::Socket>>,
    ) -> super::GitHttpAuthProvider {
        let query = self.selection.select("gitHttpAuthProvider");
        let query = query.arg_id_input("socket", socket.into());
        super::GitHttpAuthProvider {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Queries the host environment.\n\nSelects GraphQL field `host` on `Query`."]
    #[must_use]
    pub fn host(&self) -> super::Host {
        let query = self.selection.select("host");
        super::Host {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Returns a file containing an http remote url content.\n\nSelects GraphQL field `http` on `Query`."]
    #[must_use]
    pub fn http(&self, url: impl Into<String>) -> super::File {
        let query = self.selection.select("http");
        let query = query.arg("url", url.into());
        super::File {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `http` with a borrowed, reusable `QueryHttpOpts` value."]
    #[must_use]
    pub fn http_opts(&self, url: impl Into<String>, opts: &QueryHttpOpts) -> super::File {
        let query = self.selection.select("http");
        let query = query.arg("url", url.into());
        let query = if let Some(value) = &opts.name {
            query.arg("name", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.permissions {
            query.arg("permissions", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.checksum {
            query.arg("checksum", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.auth_header {
            query.arg_id_input("authHeader", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.experimental_service_host {
            query.arg_id_input("experimentalServiceHost", value.clone())
        } else {
            query
        };
        super::File {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "A unique identifier for this Query.\n\nSelects GraphQL field `id` on `Query`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Initialize a JSON value\n\nSelects GraphQL field `json` on `Query`."]
    #[must_use]
    pub fn json(&self) -> super::JsonValue {
        let query = self.selection.select("json");
        super::JsonValue {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Initialize a new LLM conversation.\n\nSelects GraphQL field `llm` on `Query`.\n\n**Experimental:** LLM support is not yet stabilized"]
    #[must_use]
    pub fn llm(&self) -> super::Llm {
        let query = self.selection.select("llm");
        super::Llm {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `llm` with a borrowed, reusable `QueryLlmOpts` value.\n\n**Experimental:** LLM support is not yet stabilized"]
    #[must_use]
    pub fn llm_opts(&self, opts: &QueryLlmOpts) -> super::Llm {
        let query = self.selection.select("llm");
        let query = if let Some(value) = &opts.model {
            query.arg("model", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.provider {
            query.arg("provider", value)
        } else {
            query
        };
        super::Llm {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Start an empty run of text and media content, independent of any conversation.\n\nAdd blocks with withText, withFile, and withData. A function exposed as an LLM tool can return the content to give the model text and media as the tool's result, e.g. a caption and a screenshot for the model to look at.\n\nSelects GraphQL field `llmContent` on `Query`.\n\n**Experimental:** LLM support is not yet stabilized"]
    #[must_use]
    pub fn llm_content(&self) -> super::LlmContent {
        let query = self.selection.select("llmContent");
        super::LlmContent {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Create a new module.\n\nSelects GraphQL field `module` on `Query`."]
    #[must_use]
    pub fn module(&self) -> super::Module {
        let query = self.selection.select("module");
        super::Module {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Create a new module source instance from a source ref string\n\nSelects GraphQL field `moduleSource` on `Query`."]
    #[must_use]
    pub fn module_source(&self, ref_string: impl Into<String>) -> super::ModuleSource {
        let query = self.selection.select("moduleSource");
        let query = query.arg("refString", ref_string.into());
        super::ModuleSource {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `moduleSource` with a borrowed, reusable `QueryModuleSourceOpts` value."]
    #[must_use]
    pub fn module_source_opts(
        &self,
        ref_string: impl Into<String>,
        opts: &QueryModuleSourceOpts,
    ) -> super::ModuleSource {
        let query = self.selection.select("moduleSource");
        let query = query.arg("refString", ref_string.into());
        let query = if let Some(value) = &opts.version {
            query.arg("version", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.ref_pin {
            query.arg("refPin", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.disable_find_up {
            query.arg("disableFindUp", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.allow_not_exists {
            query.arg("allowNotExists", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.require_kind {
            query.arg("requireKind", value)
        } else {
            query
        };
        super::ModuleSource {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The engine's identifier naming rules at an engine version.\n\nSelects GraphQL field `naming` on `Query`.\n\n**Experimental:** Identifier casing APIs are likely to change."]
    #[must_use]
    pub fn naming(&self) -> super::Naming {
        let query = self.selection.select("naming");
        super::Naming {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `naming` with a borrowed, reusable `QueryNamingOpts` value.\n\n**Experimental:** Identifier casing APIs are likely to change."]
    #[must_use]
    pub fn naming_opts(&self, opts: &QueryNamingOpts) -> super::Naming {
        let query = self.selection.select("naming");
        let query = if let Some(value) = &opts.version {
            query.arg("version", value)
        } else {
            query
        };
        super::Naming {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Load any object by its ID.\n\nSelects GraphQL field `node` on `Query`."]
    pub async fn node(
        &self,
        id: crate::Id,
    ) -> Result<Option<super::NodeClient>, crate::QueryError> {
        let query = self.selection.select("node");
        let query = query.arg("id", id);
        let query = query.select("id");
        query
            .execute_reentry::<super::NodeClient, Option<crate::Id>>(&self.session, "Node")
            .await
    }
    #[doc = "Ask the user a question.\n\nNothing is asked until an answer is selected from the returned Prompt, in the terminal of the client running the session, which shows who asks: the agent, module and function, as the engine knows them.\n\nAnswers are remembered for the session, per asking module, message and kind of answer (and, for a choice, the choices offered).\n\nA module function that asks is never reused for another call, and neither is what it returns: calls on an object it returns are made again for each call of the function.\n\nSelects GraphQL field `prompt` on `Query`.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn prompt(&self, message: impl Into<String>) -> super::Prompt {
        let query = self.selection.select("prompt");
        let query = query.arg("message", message.into());
        super::Prompt {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `prompt` with a borrowed, reusable `QueryPromptOpts` value.\n\n**Experimental:** Prompt APIs are likely to change."]
    #[must_use]
    pub fn prompt_opts(&self, message: impl Into<String>, opts: &QueryPromptOpts) -> super::Prompt {
        let query = self.selection.select("prompt");
        let query = query.arg("message", message.into());
        let query = if let Some(value) = &opts.key {
            query.arg("key", value)
        } else {
            query
        };
        super::Prompt {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Load a GraphQL introspection schema for merging.\n\nSelects GraphQL field `schema` on `Query`."]
    #[must_use]
    pub fn schema(&self, json: crate::Json) -> super::Schema {
        let query = self.selection.select("schema");
        let query = query.arg("json", json);
        super::Schema {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Creates a new secret.\n\nSelects GraphQL field `secret` on `Query`."]
    #[must_use]
    pub fn secret(&self, uri: impl Into<String>) -> super::Secret {
        let query = self.selection.select("secret");
        let query = query.arg("uri", uri.into());
        super::Secret {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `secret` with a borrowed, reusable `QuerySecretOpts` value."]
    #[must_use]
    pub fn secret_opts(&self, uri: impl Into<String>, opts: &QuerySecretOpts) -> super::Secret {
        let query = self.selection.select("secret");
        let query = query.arg("uri", uri.into());
        let query = if let Some(value) = &opts.cache_key {
            query.arg("cacheKey", value)
        } else {
            query
        };
        super::Secret {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Load the module at the given address and serve its API in the current session.\n\nA local address resolves against the caller's workspace, so a generated client can serve the module it is bound to without reaching for the workspace itself.\n\nSelects GraphQL field `serveModule` on `Query`."]
    pub async fn serve_module(&self, address: impl Into<String>) -> Result<(), crate::QueryError> {
        let query = self.selection.select("serveModule");
        let query = query.arg("address", address.into());
        query.execute_void(&self.session).await
    }
    #[doc = "Executes GraphQL operation `serveModule` with a borrowed, reusable `QueryServeModuleOpts` value."]
    pub async fn serve_module_opts(
        &self,
        address: impl Into<String>,
        opts: &QueryServeModuleOpts,
    ) -> Result<(), crate::QueryError> {
        let query = self.selection.select("serveModule");
        let query = query.arg("address", address.into());
        let query = if let Some(value) = &opts.ref_pin {
            query.arg("refPin", value)
        } else {
            query
        };
        query.execute_void(&self.session).await
    }
    #[doc = "A service with no endpoints. Add endpoints with Service.withEndpoint.\n\nSelects GraphQL field `service` on `Query`."]
    #[must_use]
    pub fn service(&self) -> super::Service {
        let query = self.selection.select("service");
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Sets a secret given a user defined name to its plaintext and returns the secret.\n\nThe plaintext value is limited to a size of 128000 bytes.\n\nSelects GraphQL field `setSecret` on `Query`."]
    #[must_use]
    pub fn set_secret(
        &self,
        name: impl Into<String>,
        plaintext: impl Into<String>,
    ) -> super::Secret {
        let query = self.selection.select("setSecret");
        let query = query.arg("name", name.into());
        let query = query.arg("plaintext", plaintext.into());
        super::Secret {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Name the current session.\n\nThe title renames the session wherever its telemetry is shown (the calling client's primary span, e.g. the CLI's command span) and labels its engine archive, as listed by dagger agent --resume. The latest title wins. Only the session's main client may set it.\n\nSelects GraphQL field `setSessionTitle` on `Query`.\n\n**Experimental:** Session APIs are likely to change."]
    pub async fn set_session_title(
        &self,
        title: impl Into<String>,
    ) -> Result<(), crate::QueryError> {
        let query = self.selection.select("setSessionTitle");
        let query = query.arg("title", title.into());
        query.execute_void(&self.session).await
    }
    #[doc = "Allocate a socket listener and return its ID. The SDK registers the server separately.\n\nSelects GraphQL field `socketListener` on `Query`."]
    pub async fn socket_listener(&self) -> Result<super::SocketListener, crate::QueryError> {
        let query = self.selection.select("socketListener");
        let id: crate::Id = query.execute(&self.session).await?;
        Ok(crate::query::reenter::<super::SocketListener>(
            &self.session,
            id,
            "SocketListener",
        ))
    }
    #[doc = "Creates source map metadata.\n\nSelects GraphQL field `sourceMap` on `Query`."]
    #[must_use]
    pub fn source_map(
        &self,
        filename: impl Into<String>,
        line: i64,
        column: i64,
    ) -> super::SourceMap {
        let query = self.selection.select("sourceMap");
        let query = query.arg("filename", filename.into());
        let query = query.arg("line", line);
        let query = query.arg("column", column);
        super::SourceMap {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Constructs an SSHFS volume.\n\nSelects GraphQL field `sshfsVolume` on `Query`."]
    #[must_use]
    pub fn sshfs_volume(
        &self,
        endpoint: impl Into<String>,
        private_key: impl Into<crate::IdInput<super::Secret>>,
    ) -> super::Volume {
        let query = self.selection.select("sshfsVolume");
        let query = query.arg("endpoint", endpoint.into());
        let query = query.arg_id_input("privateKey", private_key.into());
        super::Volume {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `sshfsVolume` with a borrowed, reusable `QuerySshfsVolumeOpts` value."]
    #[must_use]
    pub fn sshfs_volume_opts(
        &self,
        endpoint: impl Into<String>,
        private_key: impl Into<crate::IdInput<super::Secret>>,
        opts: &QuerySshfsVolumeOpts,
    ) -> super::Volume {
        let query = self.selection.select("sshfsVolume");
        let query = query.arg("endpoint", endpoint.into());
        let query = query.arg_id_input("privateKey", private_key.into());
        let query = if let Some(value) = &opts.known_hosts {
            query.arg_id_input("knownHosts", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.cache_key {
            query.arg("cacheKey", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.insecure_skip_host_key_check {
            query.arg("insecureSkipHostKeyCheck", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.experimental_service_host {
            query.arg_id_input("experimentalServiceHost", value.clone())
        } else {
            query
        };
        let query = if let Some(value) = &opts.follow_symlinks {
            query.arg("followSymlinks", value)
        } else {
            query
        };
        super::Volume {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Create a new TypeDef.\n\nSelects GraphQL field `typeDef` on `Query`."]
    #[must_use]
    pub fn type_def(&self) -> super::TypeDef {
        let query = self.selection.select("typeDef");
        super::TypeDef {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Get the current Dagger Engine version.\n\nSelects GraphQL field `version` on `Query`."]
    pub async fn version(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("version");
        query.execute(&self.session).await
    }
}
impl super::Node for Query {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
