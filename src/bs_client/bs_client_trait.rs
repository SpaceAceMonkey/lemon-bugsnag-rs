// ToDo: Decide whether the send() function
// will consume the client, or allow the
// client to stick around to be re-used.
pub trait BsClientTrait {
    fn send(&mut self) -> Result<(),()>;
    // ToDo: Possibly add client() function
    // which returns type T. Type T can be
    // constrained in the trait definition.
    // In the case of our Reqwest
    // implementation, T would be of type
    // reqwest::Request.
    // fn add_event();
}

