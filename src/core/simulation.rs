use crate::core::{Component, WaitCallbackState, WaitFuture, YieldFuture};
use std::cell::{Ref, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

#[cfg(feature = "introspection")]
use crate::core::{Introspectable, IntrospectionListener};

pub struct Simulation<'a, C: Component<'a> + 'a> {
    ready_queue: Receiver<TaskId>,
    wait_queue: Receiver<(Duration, Arc<Mutex<WaitCallbackState>>)>,
    wake_sender: WakeSender,
    wait_sender: Sender<(Duration, Arc<Mutex<WaitCallbackState>>)>,
    time_elapsed: Rc<RefCell<Duration>>,
    time_points: RefCell<BTreeMap<Duration, Vec<Arc<Mutex<WaitCallbackState>>>>>,
    main_component: Rc<RefCell<C>>,
    tasks: Rc<RefCell<HashMap<TaskId, RefCell<Task<'a>>>>>,
    id_provider: Rc<AtomicUsize>,
}

impl<'a, C: Component<'a> + Default + 'a> Default for Simulation<'a, C> {
    fn default() -> Self {
        Self::new_with_component(C::default())
    }
}

impl<'a, C: Component<'a> + Default + 'a> Simulation<'a, C> {
    
    pub fn new() -> Self {
        Self::default()
    }
    
    #[cfg(feature = "introspection")]
    pub fn new_with_introspection<I>(introspection_listener: Rc<RefCell<I>>) -> Self
    where
        C: Introspectable<'a, I>,
        I: IntrospectionListener,
    {
        Self::new_with_component_and_introspection(C::default(), introspection_listener)
    }
}

impl<'a, C: Component<'a> + 'a> Simulation<'a, C> {
    fn constr(component: C) -> Self {
        let (wake_sender, ready_queue) = channel();
        let (wait_sender, wait_queue) = channel();

        Self {
            ready_queue,
            wait_sender,
            wake_sender,
            wait_queue,
            time_elapsed: Default::default(),
            time_points: RefCell::new(BTreeMap::new()),
            main_component: Rc::new(RefCell::new(component)),
            tasks: Rc::new(RefCell::new(HashMap::new())),
            id_provider: Rc::new(AtomicUsize::default()),
        }
    }

    fn sim_api(&self) -> SimulationApi<'a> {
        SimulationApi::new(
            "main",
            self.time_elapsed.clone(),
            self.wait_sender.clone(),
            self.tasks.clone(),
            self.id_provider.clone(),
        )
    }

    pub fn new_with_component(component: C) -> Self {
        let ret = Self::constr(component);
        ret.init_component(ret.sim_api());
        ret.enqueue_tasks();
        ret
    }

    #[cfg(feature = "introspection")]
    pub fn new_with_component_and_introspection<I>(component: C, introspection_listener: Rc<RefCell<I>>) -> Self
    where
        C: Introspectable<'a, I>,
        I: IntrospectionListener,
    {
        let ret = Self::constr(component);
        let simulation_api = ret.sim_api();
        ret.init_component(simulation_api.clone());
        ret.init_introspection(simulation_api, introspection_listener);
        ret.enqueue_tasks();

        ret
    }

    fn init_component(&self, simulation_api: SimulationApi<'a>) {
        C::register_processes(self.main_component.clone(), simulation_api);
    }

    #[cfg(feature = "introspection")]
    fn init_introspection<I>(
        &self,
        simulation_api: SimulationApi<'a>,
        introspection_listener: Rc<RefCell<I>>,
    ) where
        C: Introspectable<'a, I>,
        I: IntrospectionListener,
    {
        C::register_introspection(
            self.main_component.clone(),
            simulation_api,
            introspection_listener,
        );
    }

    fn enqueue_tasks(&self) {
        for task_id in self.tasks.borrow().keys() {
            self.wake_sender
                .send(*task_id)
                .expect("Failed to wake task in init");
        }
    }

    fn get_time_points_to_wake(
        &mut self,
        current_time: &Duration,
    ) -> Vec<Arc<Mutex<WaitCallbackState>>> {
        let mut time_points = self.time_points.borrow_mut();
        let keys: Vec<_> = time_points
            .range(..=current_time)
            .map(|(k, _)| *k)
            .collect();
        let mut ret = vec![];

        for key in keys {
            let value = time_points.remove(&key);
            if let Some(callbacks) = value {
                ret.extend(callbacks);
            }
        }
        ret
    }

    pub async fn run_simulation_for(&mut self, duration: Duration) {
        let mut current_time = *self.time_elapsed.borrow();

        let end = current_time + duration;

        loop {
            loop {
                let mut idle = true;
                let to_poll = self.ready_queue.try_iter().collect::<Vec<_>>();

                if !to_poll.is_empty() {
                    for task_id in to_poll {
                        let res = match self.tasks.borrow_mut().get(&task_id) {
                            Some(task_cell) => {
                                let task = task_cell.borrow_mut();
                                let waker = Waker::from(Arc::new(TaskWaker::new(
                                    task_id,
                                    self.wake_sender.clone(),
                                )));
                                let mut context = Context::from_waker(&waker);
                                let mut locked_future =
                                    task.future.lock().expect("Failed to lock task");
                                locked_future
                                    .as_mut()
                                    .map(|future| future.as_mut().poll(&mut context))
                            }
                            _ => None,
                        };

                        if let Some(Poll::Ready(_)) = res {
                            self.tasks.borrow_mut().remove(&task_id);
                        }
                    }

                    idle = false;
                }

                self.main_component.borrow().switch();

                for (tp, state) in self.wait_queue.try_iter() {
                    let mut time_points = self.time_points.borrow_mut();
                    let entry = time_points.entry(tp);
                    let callbacks = entry.or_default();
                    callbacks.push(state);
                }

                let to_wake = self.get_time_points_to_wake(&current_time);

                if !to_wake.is_empty() {
                    for tp in to_wake.into_iter() {
                        let mut state = tp
                            .lock()
                            .expect("Trying to get WaitCallBackState in run_simulation_for");
                        state.wake();
                    }
                    idle = false;
                }

                if idle {
                    break;
                }
            }

            YieldFuture::yield_now().await;

            {
                let time_points = self.time_points.borrow_mut();
                match time_points.first_key_value() {
                    Some((next, _)) => {
                        current_time = *next;
                    }
                    _ => {
                        current_time += Duration::from_micros(1);
                    }
                }

                self.time_elapsed.replace(current_time);
            }

            if current_time >= end {
                break;
            }
        }
    }

    pub fn main_component_ref(&self) -> Ref<'_, C> {
        self.main_component.borrow()
    }
}

#[derive(Clone)]
struct SimulationApiImpl<'a> {
    time_elapsed: Rc<RefCell<Duration>>,
    wait_sender: Sender<(Duration, Arc<Mutex<WaitCallbackState>>)>,
    tasks: Rc<RefCell<HashMap<TaskId, RefCell<Task<'a>>>>>,
    id_provider: Rc<AtomicUsize>,
}

#[derive(Clone)]
pub struct SimulationApi<'a> {
    context: Rc<Vec<&'static str>>,
    implementation: SimulationApiImpl<'a>,
}

impl<'a> SimulationApi<'a> {
    fn new(
        root_context: &'static str,
        time_elapsed: Rc<RefCell<Duration>>,
        wait_sender: Sender<(Duration, Arc<Mutex<WaitCallbackState>>)>,
        tasks: Rc<RefCell<HashMap<TaskId, RefCell<Task<'a>>>>>,
        id_provider: Rc<AtomicUsize>,
    ) -> Self {
        Self {
            context: Rc::new(vec![root_context]),
            implementation: SimulationApiImpl {
                time_elapsed,
                wait_sender,
                tasks,
                id_provider,
            },
        }
    }
    pub fn time_elapsed(&self) -> Duration {
        *self.implementation.time_elapsed.borrow()
    }

    pub fn wait(&self, duration: Duration) -> impl Future<Output = ()> + use<> {
        let tp = self.time_elapsed() + duration;

        let future = WaitFuture::default();

        self.implementation
            .wait_sender
            .send((tp, future.state().clone()))
            .expect("Failed to send wait callback");
        future
    }

    pub fn spawn_process<'b>(&self, future: BoxFuture<'b, ()>)
    where
        'b: 'a,
    {
        let id = self
            .implementation
            .id_provider
            .fetch_add(1, Ordering::Relaxed) as TaskId;
        let task = RefCell::new(Task::new(future));
        self.implementation.tasks.borrow_mut().insert(id, task);
    }

    pub fn get_current_context(&self) -> &[&'static str] {
        self.context.as_slice()
    }

    pub fn sub_context(&self, name: &'static str) -> Self {
        let mut new_context = Vec::clone(&self.context);
        new_context.push(name);

        Self {
            context: Rc::new(new_context),
            implementation: self.implementation.clone(),
        }
    }
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
pub fn box_future<'a, T, F: Future<Output = T> + 'a>(future: F) -> BoxFuture<'a, T> {
    Pin::from(Box::new(future))
}

type TaskId = usize;
type WakeSender = Sender<TaskId>;

struct Task<'a> {
    future: Mutex<Option<BoxFuture<'a, ()>>>,
}

impl<'a> Task<'a> {
    fn new(future: BoxFuture<'a, ()>) -> Self {
        Task {
            future: Mutex::new(Some(future)),
        }
    }
}

struct TaskWaker {
    task_id: TaskId,
    wake_sender: WakeSender,
}

impl TaskWaker {
    fn new(task_id: TaskId, wake_sender: WakeSender) -> Self {
        Self {
            task_id,
            wake_sender,
        }
    }
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_sender
            .send(self.task_id)
            .expect("Failed to wake Task")
    }
}

#[cfg(test)]
mod tests {
    use crate::core::{ReadableSignal, Signal, Simulation, SimulationApi, WritableSignal};
    use lc_sim_proc::{Component, Switchable};
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    #[async_std::test]
    async fn test_clock() {
        #[derive(Default, Switchable, Component)]
        #[processes(clock_test, clock_setter)]
        struct TestBench {
            #[signal]
            clock: Signal<bool>,
        }

        impl TestBench {
            async fn clock_test<'a>(
                component: Rc<RefCell<Self>>,
                simulation_api: SimulationApi<'a>,
            ) {
                let component = component.clone();

                loop {
                    let wait_f = component.borrow().clock.wait_for_event();
                    wait_f.await;

                    let current_time = simulation_api.time_elapsed();
                    if component.borrow().clock.get() {
                        println!("rising edge at {current_time:?}");
                    } else {
                        println!("falling edge at {current_time:?}");
                    }
                }
            }

            async fn clock_setter<'a>(
                component: Rc<RefCell<Self>>,
                simulation_api: SimulationApi<'a>,
            ) {
                let interval = Duration::from_micros(50);

                simulation_api.wait(interval).await;
                component.borrow().clock.assign(&true);

                simulation_api.wait(interval).await;
                component.borrow().clock.assign(&false);

                simulation_api.wait(interval).await;
                component.borrow().clock.assign(&true);

                simulation_api.wait(interval).await;
                component.borrow().clock.assign(&true);

                simulation_api.wait(interval).await;
                component.borrow().clock.assign(&false);

                simulation_api.wait(interval).await;
            }
        }

        let mut simulation = Simulation::<TestBench>::default();

        simulation
            .run_simulation_for(Duration::from_millis(1))
            .await
    }
}
