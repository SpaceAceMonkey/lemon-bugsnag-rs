use url::Url;

use crate::{bs_client::bs_client_trait::BsClientTrait};

use super::bs_client_builder_options::BsClientBuilderOptions;

pub trait BsBackendBuilderTrait<T, E> {
    // ToDo: Should this be a consuming builder?
    fn build(self) -> Result<T, E>;
    fn cobble(options: &mut BsClientBuilderOptions) -> String {
        // ToDo: Consider having this function return a Url.
        // Build URL, etc.
        match &options.url {
            // ToDo: Document what happens when both a URL and individual
            // URL pieces are specified on the options struct. At the
            // moment, individual options take precedence over the URL,
            // so if you have both a URL and an options.host, the
            // options.host will not by overwritten by the URL. Later
            // code uses options.*, and not the URL. The URL exists
            // only as a convenient way for the user to specify the
            // entire URL without filling out all of the options.*
            // fields.
            Some(url) => {
                if options.scheme.is_none() {
                    options.scheme = Some(url.scheme().into());
                }

                if options.host.is_none() {
                    // If some goofball tries to use a mailto:
                    // or file: address, this will be None.
                    options.host = Some(url.host_str().unwrap().into());
                }

                if options.port.is_none() && url.port().is_some() {
                    options.port = Some(url.port().unwrap().into());
                }

                if options.endpoint.is_none() {
                    options.endpoint = Some(url.path().into());
                }
            },
            None => (),
        }

        let mut cobbled: String = String::new();
        match &options.scheme {
            Some(scheme) => {
                cobbled.push_str(&scheme);

                if !scheme.ends_with("://") {
                    cobbled.push_str(&"://");
                }
            },
            None => (),
        }

        // ToDo: Support HTTP basic auth?

        match &options.host {
            Some(host) => cobbled.push_str(&host),
            None => (),
        }

        match options.port {
            Some(port) => cobbled.push_str(&format!(":{}", port)),
            None => (),
        }

        match &options.endpoint {
            Some(endpoint) => {
                if !endpoint.starts_with("/") {
                    cobbled.push_str(&"/".to_string());
                }

                cobbled.push_str(&endpoint);
            },
            None => todo!(),
        }

        cobbled
    }
}
