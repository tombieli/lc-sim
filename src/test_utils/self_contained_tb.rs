use crate::prelude::*;
use crate::test_utils::VcdIntrospectior;
use clap::Parser;
use std::cell::RefCell;
use std::fs::File;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

#[derive(Parser)]
struct Args<const DEFAULT_SIMULATION_TIME_NS: u64> {
    /// Name of VCD file, to which result of simulation will be saved
    #[arg(short, long)]
    output: PathBuf,

    /// Duration of simulation in ns
    #[arg(default_value_t = DEFAULT_SIMULATION_TIME_NS, short = 't', long)]
    simulation_time: u64,
}

/// Same as [`main_for_tb_using_component`] but with test bench component constructed by [`Default::default`].
pub async fn main_for_tb<'a, const DEFAULT_SIMULATION_TIME_NS: u64, C>()
where
    C: Component<'a> + Default + Introspectable<'a, VcdIntrospectior<File, true>> + 'a,
{
    main_for_tb_using_component::<'a, DEFAULT_SIMULATION_TIME_NS, C>(C::default()).await;
}

/// Run main function which runs test bench component simulation for component instance created by caller.
/// 
/// It automatically handles arguments parsing. Simulation results are saved user specified file. 
/// 
/// Generic parameters:
/// - `'a` - lifetime of simulation object,
/// - `DEFAULT_SIMULATION_TIME_NS` - default simulation time, can be overridden by user.
/// - `C` - component type
pub async fn main_for_tb_using_component<'a, const DEFAULT_SIMULATION_TIME_NS: u64, C>(component: C)
where
    C: Component<'a> + Introspectable<'a, VcdIntrospectior<File, true>> + 'a,
{
    let args = Args::<DEFAULT_SIMULATION_TIME_NS>::parse();
    let file = File::create(args.output).expect("Tried to create output file");

    let intr = Rc::new(RefCell::new(VcdIntrospectior::new(
        file,
        Duration::from_nanos(1),
    )));

    let mut simulation = Simulation::new_with_component_and_introspection(component, intr);
    simulation
        .run_simulation_for(Duration::from_nanos(args.simulation_time))
        .await;
}