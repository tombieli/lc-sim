
/// Helper trait implemented by macro.
///
/// Macro creates relevant builder struct implementing [`Builder`] trait.
pub trait Buildable
    where Self: Sized
{
    /// Alias for relevant builder struct.
    ///
    /// In practice is unused because you cannot construct an instance using associated type alias.
    type ComponentBuilder: Builder<Self>;
}

/// Trait for builders that cant instantiate components. Implemented by [`Buildable`](derive@crate::prelude::Buildable) derive macro.
pub trait Builder<T> {

    /// Builds component using provided [input](crate::core::InputSignal), [output](crate::core::OutputSignal)
    /// signals and also custom parameters.
    ///
    /// See [`Buildable`](derive@crate::prelude::Buildable) derive macro documentation.
    fn build(self) -> T;
}