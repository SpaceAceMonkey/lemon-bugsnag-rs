// ToDo: Decide whether the send() function
// will consume the client, or allow the
// client to stick around to be re-used.
pub trait BsClientTrait {
    // ToDo: Should these functions be
    // getter-only on the client, or do we want
    // to allow the client to be modified after
    // it is built?
    fn get_host(&self) -> &str;

    fn set_host(
        &mut self,
        host: impl Into<String>
    ) -> &mut Self;

    fn get_port(&self) -> usize;

    fn set_port(
        &mut self,
        port: usize
    ) -> &mut Self {
        todo!()
    }

    fn set_endpoint(
        &mut self,
        endpoint: impl Into<String>
    ) -> &mut Self {
        todo!()
    }

    fn set_header(
        &mut self,
        header_name: impl Into<String>,
        header_value: impl Into<String>
    ) -> &mut Self {
        todo!()
    }

    // ToDo: Implement this? What is the
    // scenario where the user might set a
    // header and then unset that header, all
    // before calling build()? I can't think of
    // any, at the moment.
    // fn remove_header(
    //     header_name: impl Into<String>
    // ) -> &mut Self {
    //     todo!()
    // }

    // fn api_key(
    //     api_key: impl Into<String>
    // ) -> &mut Self {
    //     // Special case of add_header; call
    //     // add_header with appropriate header
    //     // name.
    //     todo!()
    // }

    // // ToDo: Generate on send().
    // // fn sent_at(
    // //     stamp: impl Into<String>
    // // ) -> &mut Self {
    // //     // Special case of add_header; call
    // //     // add_header with appropriate header
    // //     // name.
    // //     todo!()
    // // }

    // // ToDo: Probably hard-code this on send(),
    // // because our builders are only going to
    // // support the current 1.0 payload version.
    // // If BugSnag adds a 2.0 payload version,
    // // allowing the user to override it here
    // // when the rest of the code is only
    // // capable of generating 1.0 payloads would
    // // be broken.
    // // ^^ Currently, this value must be 5.
    // // fn error_reporting_payload_version(
    // //     error_reporting_payload_version: impl Into<String>
    // // ) -> &mut Self {
    // //     // Special case of add_header; call
    // //     // add_header with appropriate header
    // //     // name.
    // //     todo!()
    // // }
    
    // // ToDo: See note on error_reporting_payload_version().
    // //  Session and error-reporting payload
    // //  versions are different.
    // // fn session_api_payload_version(
    // //     session_api_payload_version: impl Into<String>
    // // ) -> &mut Self {
    // //     // Special case of add_header; call
    // //     // add_header with appropriate header
    // //     // name.
    // //     todo!()
    // // }
    
    // // ToDo: Maybe?
    // // This would allow the user to provide the
    // // entire API endpoint URL in a single
    // // string, which we would then parse into
    // // its component parts.
    // fn uri(
    //     uri: impl Into<String>
    // ) -> &mut Self {
    //     todo!()
    // }
}