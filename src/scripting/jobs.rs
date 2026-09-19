//! Bounded Promise microtask turns keep Stop and UI events responsive.
use boa_engine::{
    Context, JsNativeError, JsResult,
    job::{Job, JobExecutor},
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
#[derive(Default)]
pub(super) struct Jobs {
    queue: RefCell<VecDeque<Job>>,
    overflow: Cell<bool>,
}
impl Jobs {
    pub fn pending(&self) -> usize {
        self.queue.borrow().len() + usize::from(self.overflow.get())
    }
}
impl JobExecutor for Jobs {
    fn enqueue_job(self: Rc<Self>, job: Job, _: &mut Context) {
        if self.queue.borrow().len() >= 1024 {
            self.overflow.set(true);
        } else {
            self.queue.borrow_mut().push_back(job);
        }
    }
    fn run_jobs(self: Rc<Self>, context: &mut Context) -> JsResult<()> {
        if self.overflow.replace(false) {
            self.queue.borrow_mut().clear();
            return Err(JsNativeError::error()
                .with_message("Promise queue limit exceeded")
                .into());
        }
        for _ in 0..64 {
            let job = self.queue.borrow_mut().pop_front();
            match job {
                Some(Job::PromiseJob(job)) => {
                    job.call(context)?;
                }
                Some(Job::GenericJob(job)) => {
                    job.call(context)?;
                }
                Some(_) => {
                    return Err(JsNativeError::error()
                        .with_message("Unsupported native job type")
                        .into());
                }
                None => break,
            }
        }
        context.clear_kept_objects();
        Ok(())
    }
}
