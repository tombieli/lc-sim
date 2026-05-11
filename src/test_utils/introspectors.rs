use crate::core::{IntrospectionListener, ReadableSignal, SignalData};
use std::any::type_name;
use std::hint::black_box;
use std::time::Duration;

/// Simple introspector which prints all events into console using [`println` macro](std::println).
pub struct PrintIntrospector;

impl IntrospectionListener for PrintIntrospector {
    fn initializing_new_component(&mut self, path: &[&'static str]) {
        println!("Initializing component: {:?}", path);
    }

    fn new_component_initialized(&mut self, path: &[&'static str]) {
        println!("Component initialized: {:?}", path);
    }

    fn new_signal_created<T: SignalData, S: ReadableSignal<T>>(
        &mut self,
        context: &[&'static str],
        name: impl AsRef<str>,
        _: &S,
    ) {
        let ty_name = type_name::<T>();
        let name = name.as_ref();

        println!(
            "New signal created: {:?}, {:?} :: {} with width {}",
            context,
            name,
            ty_name,
            T::WIDTH
        );
    }

    fn signal_value_changed<T: SignalData>(
        &mut self,
        timestamp: &Duration,
        context: &[&'static str],
        name: impl AsRef<str>,
        value: &T,
    ) {
        let name = name.as_ref();
        let bits = value.bit_iter().collect::<Vec<bool>>();
        let mut bits_str = "b".to_string();

        for b in bits.into_iter().rev() {
            if b {
                bits_str.push('1');
            } else {
                bits_str.push('0');
            }
        }

        let as_str = if let Some(s) = value.description() {
            format!("{s}: {bits_str}")
        } else {
            bits_str
        };
        println!("{timestamp:?}: Signal {context:?}, {name:?} changed to: {as_str}");
    }
}

/// Instrospector which does nothing but using [`black_box`] function. It could be used to check
/// performance impact due to introspector usage.
pub struct NopBlackBoxIntrospector;

impl IntrospectionListener for NopBlackBoxIntrospector {
    fn initializing_new_component(&mut self, path: &[&'static str]) {
        black_box(path);
    }

    fn new_component_initialized(&mut self, path: &[&'static str]) {
        black_box(path);
    }

    fn new_signal_created<T: SignalData, S: ReadableSignal<T>>(
        &mut self,
        context: &[&'static str],
        name: impl AsRef<str>,
        signal: &S,
    ) {
        black_box(context);
        black_box(name);
        black_box(signal);
    }

    fn signal_value_changed<T: SignalData>(
        &mut self,
        timestamp: &Duration,
        context: &[&'static str],
        name: impl AsRef<str>,
        value: &T,
    ) {
        black_box(timestamp);
        black_box(context);
        black_box(name);
        black_box(value);
    }
}
