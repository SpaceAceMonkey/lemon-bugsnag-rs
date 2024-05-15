use reqwest::ClientBuilder;

use crate::{client::builder::BuilderOptions, event::notifier::Notifier};

pub struct ClientBuilderReqwestSessionAsync {
  pub client_builder: ClientBuilder,
  pub(crate) options: BuilderOptions,
  pub(crate) api_key: Option<String>,
  pub(crate) payload_version: String,
  pub(crate) notifier: Option<Notifier>,
  // pub(crate) events: Option<Vec<Event>>,
}

/* A)
src/
    client/
        error/
            notifier.rs
            app.rs
            ...
        session/
    payload/
        error/
        session/
    traits/
        traitsA.rs
        traitsB.rs
 */

 /* B)
src/
    error/
        notifier.rs
        app.rs
        ureq/
            ureq_sync.rs
        ...
    session/
        notifier.rs
        app.rs
        ...
 */