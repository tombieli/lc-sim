# LC Sim

LC Sim is logic circuit simulation utility written in Rust. In its main principles is imitating VHDL.

Author: Tomasz Bieliński, Gdańsk University of Technology, Poland

E-mail: <tomasz.bielinski@pg.gda.pl>

## Usage in Your project

To use this crate in your project add following to your `Cargo.toml`:

```toml
[dependencies]
lc-sim = { git = "https://github.com/tombieli/lc-sim.git", branch = "main" }
```

or if you want to use released version:

```toml
[dependencies]
lc-sim = { git = "https://github.com/tombieli/lc-sim.git", tag = "1.0.0" }
```

add import in Your code:

```rust
use lc_sim::prelude::*;
```

For more information about usage see [example](examples/counter_test_bench.rs) and documentation below.

# Main concepts

## Signal

Signals are data carriers that allow to exchange data between [components](#component) or 
to implement [component's](#component) internal state. In this framework signals
are represented by [`Signal`](core::Signal), [`InputSignal`](core::InputSignal) and
[`OutputSignal`](core::OutputSignal) generic structures. In signals you can use any data type
that implements [`SignalData`](core::SignalData) trait. [`SignalData`](core::SignalData) 
is implemented for all basic signed and unsigned integer types like [`isize`], [`usize`],
[`i8`], [`u8`], [`i16`], [`u16`], ... etc., and also for [`bool`] type. [`SignalData`](core::SignalData) is also
implemented for array of types and tuples of types that implement [`SignalData`](core::SignalData).

Currently, there are no types that mimic `std_logic` special values like `'Z'`,`'U'`,`'X'` etc. 
Also preferred way to implement multi bit data is usage of integer type or Rust's enums, but usage off 
array of signals is supported (See [`Multiplexer`](components::Multiplexer) and [`Demultiplexer`](components::Demultiplexer)).

## Process

Process is an imperative description of some [component's](#component) functionality, at leat in VHDL ☺. Their additional feature
is to organize tests in tests bench. In LC Sim framework processes are [component's](#component) associated function.
Processes can be implemented manually or using [process macro](#process-attribute-macro). Manually implemented process
functions are usually used for explicit simulation implementation fragments, like clock generation or as test bench process.
On other hand, process implemented with [marco](#process-attribute-macro) are used to implements [component's](#component) logic.

Below there is example of using both ways to implement process:

```rust
use lc_sim::core;
use lc_sim::prelude::*;
use lc_sim::simulation_utils::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;


#[derive(Switchable, Component, Buildable)]
#[processes(generate_clock, counter_process)]
struct ProcessesExample {
    #[signal]
    clk: Signal<bool>,
    #[signal]
    counter: Signal<u8>
}

impl ProcessesExample {
    async fn generate_clock<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        let half = Duration::from_micros(50);
        loop {
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&false);
            simulation_api.wait(half).await;
            component.borrow().clk.assign(&true);
        }
    }
    
    #[process(clk)]
    fn counter_process(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.clk.rising_edge() {
            let new_value = comp.counter.get() + 1;
            comp.counter.assign(&new_value);
        }
    }
}

#[async_std::main]
async fn main() {
    let mut simulation: Simulation<ProcessesExample> = Simulation::new();

    simulation
        .run_simulation_for(Duration::from_micros(100) * 5)
        .await;
}
```

which is roughly equivalent to:

```vhdl
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity test_bench is
end entity test_bench;

architecture test of test_bench is
  signal clk  : std_logic;
  signal counter : std_logic_vector(8 downto 0) := (others => '0');
begin
  generate_clock:
  process begin
    loop
        wait for 50 ms;
        clk <= '0';
        wait for 50 ms;
        clk <= '1';
    end loop;
  end process generate_clock;


  counter_process:
  process(clk) begin
    if rising_edge(clk) then
        counter <= std_logic_vector(unsigned(counter) + 1);
    end if;
  end process counter_process;
  
end architecture test;
```


## Component

Components are building blocks of logic circuits. They allow to organize functionality of circuit into smaller blocks. 
Typical example of such block is [`Memory` component](components::Memory). Simulation needs to consist of at least one component,
called top level component or main. Such component act as a test bench or simulation setup and often contains [`ClockGenerator`](simulation_utils::ClockGenerator).

Components need to implement [`Switchable` trait](core::Switchable) and [`Component` trait](core::Component). Also it is
good if they implement [`Buildable` trait](core::Buildable). This makes it easer to embed them into other components with
[`component` attribute](#component-attribute).

Additionally, to perform some debug or runtime introspection component can implement [`Introspectable` trait](core::Introspectable) 
(you must opt-in `introspection` feature first).

# Macros

## `Switchable` trait derivation

[`Switchable`](core::Switchable) trait implementation is fairly simple. It implements function [`switch`](core::Switchable::switch)
that calls relevant [`switch`](core::Switchable::switch) for all component's marked with [`signal` attribute](#signal-attribute) or
[`component` attribute](#component-attribute). Following code:

```rust
use lc_sim::prelude::*;
use lc_sim::simulation_utils::*;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::core;

#[derive(Switchable)]
struct SimpleComponent {
    #[signal]
    clk: Signal<bool>,
    #[component]
    clock_generator: Rc<RefCell<ClockGenerator<50>>>,
}

fn main() {}
```

should such output:

```rust
use lc_sim::prelude::*;
use lc_sim::simulation_utils::*;
use std::cell::RefCell;
use std::rc::Rc;

struct SimpleComponent {
    clk: Signal<bool>,
    clock_generator: Rc<RefCell<ClockGenerator<50>>>,
}

impl Switchable for SimpleComponent {
    fn switch(&self) {
        self.clk.switch();
        self.clock_generator.switch();
    }
}

fn main() {}
```

## `Component` trait derivation

[`Component`](core::Component) derivation implements [`register_processes`](core::Component::register_processes).
In this function two things happen:

1. All processes mentioned in [`processes` attribute](#processes-attribute) are registered in simulation.
2. [`register_processes`](core::Component::register_processes) function is called for all subcomponents marked with [`component` attribute](#component-attribute).

Following code:

```rust
use lc_sim::prelude::*;
use lc_sim::simulation_utils::*;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::core;

#[derive(Switchable, Component)]
#[processes(clock_watcher)]
// **Important:** ^---- do not forget to use processes attribute, to register all processes. 
struct SimpleComponent {
    #[signal]
    clk: Signal<bool>,
    #[component]
    clock_generator: Rc<RefCell<ClockGenerator<50>>>,
}

impl SimpleComponent {
    #[process(clk)]
    fn clock_watcher(component: Rc<RefCell<Self>>) {
        if component.borrow().clk.rising_edge() {
            // Do something
        }
    }
}

fn main() {}
```

will be equivalent to:

```rust
use lc_sim::prelude::*;
use lc_sim::simulation_utils::*;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::core;

struct SimpleComponent {
    clk: Signal<bool>,
    clock_generator: Rc<RefCell<ClockGenerator<50>>>,
}

impl SimpleComponent {
    #[process(clk)]
    fn clock_watcher(component: Rc<RefCell<Self>>) {
        if component.borrow().clk.rising_edge() {
            // Do something
        }
    }
}

impl Switchable for SimpleComponent {
    fn switch(&self) {
        // switch implementation
    }

}

impl<'a> Component<'a> for SimpleComponent {
    fn register_processes(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        {
            // Ugly code that registers `clock_watcher` process
        }
        {
            let sub = component.borrow().clock_generator.clone();
            Component::register_processes(
                sub,
                simulation_api.sub_context("clock_generator"),
            );
        }
    }
}

fn main() {}
```

## `Buildable` trait derivation

This macro implements [`Buildable`](core::Buildable) trait, but more importantly it creates new struct that implements
[`Builder`](core::Builder) trait. The main purpose of `Builder` is to be used in subcomponent creation and wiring using
[`component`](#component-attribute). [`Buildable` macro](derive@prelude::Buildable) scans field list and does following:

- Fields marked with [`input` attribute](#input-attribute), [`output` attribute](#output-attribute) and also fields with
  types [`InputSignal`](core::InputSignal) or [`OutputSignal`](core::OutputSignal) are put in `Builder` struct and are
  considered component's external interface,
- Fields marked with [`init` attribute](#init-attribute) are initialized with expression written within [`init` attribute](#init-attribute),
- Fields marked with [`component` attribute](#component-attribute) are constructed using subcomponent's [`Builder`](core::Builder)
  according to wiring specified inside [`component` attribute](#component-attribute),
- Other fields are initialized with [`Default::default()`] expression.

Also fields defined in [`parameters` attribute](#parameters-attribute) are included in `Builder` struct. Finally, if builder
struct does not contain any fields (except `_phantom`) the [`Default`] trait is implemented for the component.

This example shows briefly above concepts:

```rust
use std::time::Duration;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;
use lc_sim::core;


#[derive(Switchable, Component, Buildable)]
#[processes(counter_process, output_setter)]
struct DelayedCounter {
    clk_i: InputSignal<bool>,
    rst_i: InputSignal<bool>,
    #[signal]
    internal_state: Signal<u8>,
    state_o: OutputSignal<u8>,
}

impl DelayedCounter {
    #[process(clk_i, rst_i)]
    fn counter_process(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.internal_state.assign(&0);
        } else if comp.clk_i.rising_edge() {
            let new_value = comp.internal_state.get() + 1;
            comp.internal_state.assign(&new_value);
        }
    }

    #[process(clk_i, rst_i)]
    fn output_setter(component: Rc<RefCell<Self>>) {
        let comp = component.borrow();
        if comp.rst_i.get() {
            comp.state_o.assign(&0);
        } else if comp.clk_i.rising_edge() {
            comp.state_o.assign(&comp.internal_state.get());
        }
    }
}

#[derive(Switchable, Component, Buildable)]
#[processes(clock_generator)]
#[parameters(
    clock_interval: Duration
)]
struct DynClockGenerator {
    clk_o: OutputSignal<bool>,
    #[init(clock_interval / 2)]
    clock_half: Duration,
}

impl DynClockGenerator {
    async fn clock_generator<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
        let half = component.borrow().clock_half;
        loop {
            simulation_api.wait(half).await;
            component.borrow().clk_o.assign(&false);
            simulation_api.wait(half).await;
            component.borrow().clk_o.assign(&true);
        }
    }
}

#[derive(Switchable, Component, Buildable)]
#[processes(sim_start)]
struct TopLevel {
    #[signal]
    rst: Signal<bool>,
    #[signal]
    clk: Signal<bool>,
    #[signal]
    counter_result: Signal<u8>,
    #[component(
        clk_o => clk,
        clock_interval := Duration::from_micros(100)
    )]
    generator: Rc<RefCell<DynClockGenerator>>,

    #[component(
        rst_i => rst,
        clk_i => clk,
        state_o => counter_result
    )]
    counter: Rc<RefCell<DelayedCounter>>,
}

impl TopLevel {
    async fn sim_start<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
      component.borrow().rst.assign(&true);
      simulation_api.wait(Duration::from_micros(200)).await;
      component.borrow().rst.assign(&false);
    }
}

fn main() {}
```

will be translated to (other `impl` than for [`Builder`](core::Builder) and [`Buildable`](core::Buildable) are omitted).

```rust
use std::time::Duration;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;

struct DelayedCounter {
  clk_i: InputSignal<bool>,
  rst_i: InputSignal<bool>,
  internal_state: Signal<u8>,
  state_o: OutputSignal<u8>,
}

pub struct DelayedCounterBuilder {
  pub clk_i: InputSignal<bool>,
  pub rst_i: InputSignal<bool>,
  pub state_o: OutputSignal<u8>,
  pub _phantom: std::marker::PhantomData<()>,
}

impl Builder<DelayedCounter> for DelayedCounterBuilder {
  fn build(self) -> DelayedCounter {
    let clk_i = self.clk_i;
    let rst_i = self.rst_i;
    let state_o = self.state_o;
    let internal_state: Signal<u8> = { Default::default() };
    DelayedCounter {
      internal_state,
      clk_i,
      rst_i,
      state_o,
    }
  }
}


impl Buildable for DelayedCounter {
  type ComponentBuilder = DelayedCounterBuilder;
}


struct DynClockGenerator {
  clk_o: OutputSignal<bool>,
  clock_half: Duration,
}

pub struct DynClockGeneratorBuilder {
  pub clk_o: OutputSignal<bool>,
  pub clock_interval: Duration,
  pub _phantom: std::marker::PhantomData<()>,
}

impl Builder<DynClockGenerator> for DynClockGeneratorBuilder {
  fn build(self) -> DynClockGenerator {
    let clk_o = self.clk_o;
    let clock_interval = self.clock_interval;
    DynClockGenerator {
      clock_half: { clock_interval / 2 },
      clk_o,
    }
  }
}

impl Buildable for DynClockGenerator {
  type ComponentBuilder = DynClockGeneratorBuilder;
}

struct TopLevel {
  rst: Signal<bool>,
  clk: Signal<bool>,
  counter_result: Signal<u8>,
  generator: Rc<RefCell<DynClockGenerator>>,
  counter: Rc<RefCell<DelayedCounter>>,
}

pub struct TopLevelBuilder {
  pub _phantom: std::marker::PhantomData<()>,
}

impl Builder<TopLevel> for TopLevelBuilder {
  fn build(self) -> TopLevel {
    let rst: Signal<bool> = { Default::default() };
    let clk: Signal<bool> = { Default::default() };
    let counter_result: Signal<u8> = { Default::default() };
    let generator = Rc::new(RefCell::new(DynClockGeneratorBuilder {
      clk_o: (&clk).into(),
      clock_interval: {
        Duration::from_micros(100)
      },
      _phantom: Default::default(),
    }.build()));
    let counter = Rc::new(RefCell::new(DelayedCounterBuilder {
      rst_i: (&rst).into(),
      clk_i: (&clk).into(),
      state_o: (&counter_result).into(),
      _phantom: Default::default(),
    }.build()));
    TopLevel {
      rst,
      clk,
      counter_result,
      generator,
      counter,
    }
  }
}

impl Buildable for TopLevel {
  type ComponentBuilder = TopLevelBuilder;
}

impl Default for TopLevel {
  fn default() -> Self { TopLevelBuilder { _phantom: Default::default() }.build() }
}

fn main() {}
```

## `Introspectable` trait derivation

[`Introspectable` trait](core::Introspectable) allows to debug components with some instrospector like [`PrintIntrospector`](test_utils::PrintIntrospector) or [`VcdIntrospectior`](test_utils::VcdIntrospectior).
To use it mark your component (and subcomponents) with `#[derive(Introspectable)]`, ensure that you opt in for `introspection` feature in this crate,
and create simulation with [`Simulation::new_with_introspection`](core::Simulation::new_with_introspection) 
or [`Simulation::new_with_component_and_introspection`](core::Simulation::new_with_component_and_introspection) function.

## `process` attribute macro

<div class="warning">

Do not confuse with [`processes` attribute](#processes-attribute).

</div>

The purpose `process` attribute macro is to implement boilerplate code for sensitivity list. In list, you can use and 
[`InputSignal`](core::InputSignal) and [`Signal`](core::Signal) component's fields. In case of an array of signals you need
to use some array expression like `data_i[..]` or `data_i[0..1]`. It requires at least one entry on sensitivity list.
**Do not use this macro if you don't have any signals to put to sensitivity list.**

Also `process` macro allows to strip out `simulation_api` parameter if such is not used. 

Sample usage:

```ignore
#[process(clk)]
fn counter_process(component: Rc<RefCell<Self>>) {
    let comp = component.borrow();
    if comp.clk.rising_edge() {
        let new_value = comp.counter.get() + 1;
        comp.counter.assign(&new_value);
    }
}
```

It is roughly equivalent to VHDL following VHDL code:

```vhdl
counter_process:
process(clk) begin
  if rising_edge(clk) then
      counter <= std_logic_vector(unsigned(counter) + 1);
  end if;
end process counter_process;
```

<div class="warning">

Marking function with `process` macro only is not sufficient to run it in simulation. To achieve this **you have to
remember to use [`processes` attribute](#processes-attribute)**

</div>


## `processes` attribute

<div class="warning">

Do not confuse with [`process` attribute macro](#process-attribute-macro).

</div>

The purpose of `processes` attribute is to register all processes in simulation runtime (It is implemented by [`Component` derivation](#component-trait-derivation)).
It accepts functions with following signature:

```ignore
async fn counter_process<'a>(component: Rc<RefCell<Self>>, simulation_api: SimulationApi<'a>) {
    // ...
}
```

However, the signature can be stripped to shorter from using [`process` attribute macro](#process-attribute-macro):

```ignore
#[process(rst_i, clk_i)]
fn counter_process(component: Rc<RefCell<Self>>) {
    // ...
}
```

Below is sample usage:

```ignore
#[derive(Switchable, Component)]
#[processes(counter_process, output_setter)]
struct DelayedCounter {
  // ...
}
```

## `signal` attribute

Should mark all signals that aren't marked with [`input`](#init-attribute) nor [`output`](#output-attribute). Usually all
fields of type [`Signal`](core::Signal) or array of [`Signal`](core::Signal) should be marked with this attribute. It is
used in [`Switchable` trait](#switchable-trait-derivation) derivation and also in [`Buildable` trait](#buildable-trait-derivation)
derivation.

## `input` attribute

Marks input signals. For type [`InputSignal`](core::InputSignal) is inferred and don't have to be specified. For every 
other input signal type it is compulsory (i.e. array of [`InputSignal`](core::InputSignal)). It is used in 
[`Buildable` trait](#buildable-trait-derivation) derivation.

## `output` attribute

Marks output signals. For type [`OutputSignal`](core::OutputSignal) is inferred and don't have to be specified. For every
other output signal type it is compulsory (i.e. array of [`OutputSignal`](core::OutputSignal)). It is used in
[`Buildable` trait](#buildable-trait-derivation) derivation.

## `component` attribute

Attribute used by [`Switchable` trait derivation](#switchable-trait-derivation), [`Component` trait derivation](#component-trait-derivation)
and [`Buildable` trait derivation](#buildable-trait-derivation). Needs to be placed on field with type `Rc<RefCell<C>>` where `C` is some component.

```ignore
#[derive(Switchable, Component, Buildable)]
struct SomeComponent {
    #[signal]
    rst: Signal<bool>,
    #[signal]
    clk: Signal<bool>,
    #[signal]
    counter_result: Signal<u8>,
    #[component(
        clk_o => clk,
        clock_interval := Duration::from_micros(100)
    )]
    generator: Rc<RefCell<DynClockGenerator>>,

    #[component(
        rst_i => rst,
        clk_i => clk,
        state_o => counter_result
    )]
    counter: Rc<RefCell<DelayedCounter>>,
}
```

In `component` attribute there should be 0 or more entries describing one of following:

- Signal bind - with syntax `<subcomponent signal> => <implemented component signal>` - for instance: `clk_i => clk`.
  On right side of signal bind expression there can be either signal name, or an array expression with signal names,
  like in example: `data_i => [i0, i1, i2]`.
- Runtime parameter assignment `<parameter in subcomponent> := <expresion>` - for instance: `clock_interval := Duration::from_micros(100)`
  Expression can contain references to generic parameters of struct, and also to parameters defined in [`parameters` attribute](#parameters-attribute).

## `parameters` attribute

Parameters attribute allows to add any custom runtime parameters to [`Builder`](core::Builder) implementation. For instance:

```rust
use std::time::Duration;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;
use lc_sim::core;

#[derive(Switchable, Component, Buildable)]
#[parameters(
    clock_interval: Duration
)]
struct DynClockGenerator {
    clk_o: OutputSignal<bool>,
    #[init(clock_interval / 2)]
    clock_half: Duration,
}

fn main(){}
```

adds to [`Builder`](core::Builder) field that can be used later by [`init` attribute](#init-attribute):

```rust
use std::time::Duration;
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;

struct DynClockGenerator {
  clk_o: OutputSignal<bool>,
  clock_half: Duration,
}

pub struct DynClockGeneratorBuilder {
  pub clk_o: OutputSignal<bool>,
  pub clock_interval: Duration,
  pub _phantom: std::marker::PhantomData<()>,
}

impl Builder<DynClockGenerator> for DynClockGeneratorBuilder {
  fn build(self) -> DynClockGenerator {
    let clk_o = self.clk_o;
    let clock_interval = self.clock_interval;
    DynClockGenerator {
      clock_half: { clock_interval / 2 },
      clk_o,
    }
  }
}

impl Buildable for DynClockGenerator {
  type ComponentBuilder = DynClockGeneratorBuilder;
}

fn main() {}
```

## `init` attribute

This attribute allows to initialize components field in non-standard way. Handled by [`Buildable` trait](#buildable-trait-derivation) derivation.
If it's absent, then unmarked field is initialized with [`Default::default`].
Usually is accompanied by [`parameters` attribute](#parameters-attribute). However, it can be used without it:

```rust
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;
use lc_sim::core;

#[derive(Switchable, Component, Buildable)]
pub struct SampleComponent {
    clk_i: InputSignal<bool>,
    #[init(std::array::from_fn::<_,250,_>(|i| i as u32).into_iter().collect())]
    vector1: Vec<u32>,
    #[init(vec![1,2,3,4,5])]
    vector2: Vec<u32>,
    data_o: OutputSignal<u32>,
}

fn main(){}
```

should generate following code:

```rust
use std::cell::RefCell;
use std::rc::Rc;
use lc_sim::prelude::*;
use lc_sim::core;

pub struct SampleComponent {
  clk_i: InputSignal<bool>,
  vector1: Vec<u32>,
  vector2: Vec<u32>,
  data_o: OutputSignal<u32>,
}

pub struct SampleComponentBuilder {
    pub clk_i: InputSignal<bool>,
    pub data_o: OutputSignal<u32>,
    pub _phantom: std::marker::PhantomData<()>,
}

impl Builder<SampleComponent> for SampleComponentBuilder {
    fn build(self) -> SampleComponent {
        let clk_i = self.clk_i;
        let data_o = self.data_o;
        SampleComponent {
            vector1: { std::array::from_fn::<_, 250, _>(|i| i as u32).into_iter().collect() },
            vector2: { vec![1, 2, 3, 4, 5] },
            clk_i,
            data_o,
        }
    }
}

impl Buildable for SampleComponent {
    type ComponentBuilder = SampleComponentBuilder;
}

fn main(){}
```