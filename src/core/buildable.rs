
pub trait Buildable
    where Self: Sized
{
    type ComponentBuilder: Builder<Self>;
}


pub trait Builder<T> {
    fn build(self) -> T;
}