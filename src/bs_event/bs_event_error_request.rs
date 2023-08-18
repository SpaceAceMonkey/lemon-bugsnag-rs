use std::collections::HashMap;

pub struct BsEventErrorRequest {
    client_ip: Option<String>,
    // ToDo: Auto-fill this from the headers set in the BsClientBuilderOptions
    // struct on the client builder? Maybe provide a .auto_headers() function
    // that will do that if the user wishes it?
    headers: Option<HashMap<String, String>>,
    http_method: Option<String>,
    url: Option<String>,
    referer: Option<String>
}