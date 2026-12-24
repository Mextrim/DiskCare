use eframe::egui;
use std::sync::mpsc::{self, Receiver, SendError};

// Wake the UI when a worker publishes a result, even if the window is idle.
pub struct Sender<T> {
    inner: Option<mpsc::Sender<T>>,
    context: egui::Context,
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            context: self.context.clone(),
        }
    }
}

impl<T> Sender<T> {
    pub fn send(&self, value: T) -> Result<(), SendError<T>> {
        self.inner.as_ref().unwrap().send(value)?;
        self.context.request_repaint();
        Ok(())
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        // A worker can exit without sending, for example after a panic.
        drop(self.inner.take());
        self.context.request_repaint();
    }
}

pub fn channel<T>(context: &egui::Context) -> (Sender<T>, Receiver<T>) {
    let (inner, receiver) = mpsc::channel();
    (
        Sender {
            inner: Some(inner),
            context: context.clone(),
        },
        receiver,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    #[test]
    fn results_and_worker_exit_wake_the_ui() {
        let context = egui::Context::default();
        let wakes = Arc::new(AtomicUsize::new(0));
        let counter = wakes.clone();
        context.set_request_repaint_callback(move |_| {
            counter.fetch_add(1, Ordering::Relaxed);
        });
        for _ in 0..3 {
            let _ = context.run(Default::default(), |_| {});
        }
        let before = wakes.load(Ordering::Relaxed);
        let (sender, receiver) = channel(&context);
        sender.send(42).unwrap();
        assert_eq!(receiver.try_recv().unwrap(), 42);
        assert!(wakes.load(Ordering::Relaxed) > before);
        for _ in 0..3 {
            let _ = context.run(Default::default(), |_| {});
        }
        let before_drop = wakes.load(Ordering::Relaxed);
        drop(sender);
        assert!(matches!(
            receiver.try_recv(),
            Err(mpsc::TryRecvError::Disconnected)
        ));
        assert!(wakes.load(Ordering::Relaxed) > before_drop);
    }
}
