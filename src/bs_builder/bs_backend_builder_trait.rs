use url::Url;

use crate::{bs_client::bs_client_trait::BsClientTrait, bs_error::bs_error::{BsError, BsErrorType}};

use super::bs_client_builder_options::BsClientBuilderOptions;

pub trait BsBackendBuilderTrait<T, E> {
    // ToDo: Should this be a consuming builder? I think it has to be, in case the implementation
    // needs to do something that requires ownership of self. For instance, this build() calls
    // build() on one of its members, and that second build() consumes self.
    fn build(self) -> Result<T, E>;
    fn cobble(options: BsClientBuilderOptions) -> Result<String, crate::bs_error::bs_error::BsError> {
        // ToDo: Consider having this function return a Url.
        // Build URL, etc.
        let url = if options.url.is_some() {
            let mut url = options.url.clone().unwrap();
            if options.scheme.is_some() {
                if url.set_scheme(options.scheme.clone().unwrap().as_str()).is_err() {
                    return Err(BsError::new(
                        BsErrorType::Unknown,
                        "Error setting URL scheme".to_string(),
                        None
                    ))
                }
            }

            if options.host.is_some() {
                url.set_host(options.host.clone().as_deref())?;
            }

            if options.port.is_some() {
                if url.set_port(options.port.clone()).is_err() {
                    return Err(BsError::new(
                        BsErrorType::Unknown,
                        "Error setting URL port".to_string(),
                        None
                    ))
                }
            }

            if options.endpoint.is_some() {
                url.set_path(options.endpoint.clone().as_deref().unwrap());
            }

            url
        } else {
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

            Url::parse(&cobbled)?
        };

        Ok(url.to_string())
    }
}
