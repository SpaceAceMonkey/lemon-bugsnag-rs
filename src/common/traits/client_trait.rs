/// Supertrait for synchronous and asynchronous client traits.
//
// ToDo: Think about threading. Should these or other of our structs be Sync?
// Should we be using Arcs to wrap clients or builders?
pub trait ClientTrait: Sized {}
