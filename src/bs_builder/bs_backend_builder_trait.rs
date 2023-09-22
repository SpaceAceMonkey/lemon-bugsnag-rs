use crate::{bs_client::bs_client_trait::BsClientTrait, bs_error::bs_error::BsError};

use super::bs_client_builder_options::BsClientBuilderOptions;

pub trait BsBackendBuilderTrait {
    // fn client_builder(&mut self) -> T;
    fn build(&mut self) -> Result<Box<dyn BsClientTrait>, BsError>;
    fn cobble(options: &mut BsClientBuilderOptions) -> String where Self: Sized {
        // Build URL, etc.
        match &options.url {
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
                    options.endpoint = Some(url.scheme().into());
                }
            },
            None => (),
        }

        if options.api_key.is_some() {
            let mut headers = options.headers.clone().unwrap();
            headers.insert(
                "Bugsnag-Api-Key".into()
                , options.api_key.clone().unwrap()
            );
        }

        let mut cobbled: String = String::new();
        match &options.scheme {
            Some(scheme) => {
                if !scheme.ends_with("://") {
                    cobbled.push_str(&"://");
                }

                cobbled.push_str(&scheme);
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
                    cobbled.push_str(&endpoint);
                }

                cobbled.push_str(&endpoint);
            },
            None => todo!(),
        }

        cobbled
    }
}
