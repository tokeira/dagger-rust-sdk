//! Generated bindings owned by the GraphQL `ForwardLevel` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "How a binding can forward a service endpoint. Each level permits less forwarding than the level before it."]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde :: Deserialize, serde :: Serialize)]
pub enum ForwardLevel {
    #[doc = "Forwarding is permitted to a unix socket, to any TCP port, or to a native connection."]
    #[serde(rename = "ANY_PROTOCOL")]
    AnyProtocol,
    #[doc = "Forwarding is permitted only at the IP layer: all ports, UDP, and the IP address of the client are kept.\n\nUse this for FTP, SIP, and access control by IP address. Only a port of a container can have this level."]
    #[serde(rename = "IP")]
    Ip,
    #[doc = "Forwarding is permitted only to a TCP port.\n\nUse this for servers whose clients connect again to the same address, for example to follow URLs."]
    #[serde(rename = "TCP_ANY_PORT")]
    TcpAnyPort,
    #[doc = "Forwarding is permitted only to a TCP port with the same number.\n\nUse this for servers that tell clients their port."]
    #[serde(rename = "TCP_SAME_PORT")]
    TcpSamePort,
}
impl crate::__private::ModuleInputCodec for ForwardLevel {
    fn decode_input(
        value: &crate::__private::ModuleJson,
        _context: &crate::__private::ModuleContextBase,
    ) -> Result<Self, crate::__private::DecodeError> {
        crate::__private::decode_string_value(value)
    }
}
impl crate::__private::ModuleOutputCodec for ForwardLevel {
    fn encode_output<'a>(
        self,
        _context: &'a crate::__private::ModuleContextBase,
    ) -> crate::__private::ModuleBoxFuture<
        'a,
        Result<crate::__private::ModuleJson, crate::__private::EncodeError>,
    >
    where
        Self: 'a,
    {
        crate::__private::encode_string_value(self)
    }
}
