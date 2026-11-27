//! The plugin's own way of asking the user something.
//!
//! The host's dialog is drawn on the application's thread: the ask
//! returns at once, and the answer comes back through the plugin's
//! own table. The plugin asks one question at a time — the answer
//! carries no identifier for the question it answers — and matches
//! the answer to the question by their order.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Mutex;

use keepass_plugin_api::Dialog;

/// How long the plugin waits between the checks that it is stopping.
const WAIT: std::time::Duration = std::time::Duration::from_millis(50);

/// The answer to a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// Whether the user accepted the dialog.
    pub accepted: bool,
    /// The values the user typed, in the order the dialog's fields
    /// carry them.
    pub values: Vec<String>,
}

impl Answer {
    /// An answer that carries the values given.
    pub fn accepted(values: Vec<String>) -> Self {
        Self {
            accepted: true,
            values,
        }
    }

    /// An answer that carries nothing: the user did not accept the
    /// dialog.
    pub fn refused() -> Self {
        Self {
            accepted: false,
            values: Vec::new(),
        }
    }

    /// The value of the field at the place given.
    pub fn value(&self, place: usize) -> Option<&str> {
        self.values.get(place).map(String::as_str)
    }
}

/// The user the plugin asks.
pub trait User: Send + Sync {
    /// Ask the user a question, and wait for the answer.
    ///
    /// The answer is `None` when the user did not answer, or when the
    /// host could not show the question.
    fn ask(&self, dialog: &Dialog) -> Option<Answer>;

    /// Ask the user a question, without waiting for the answer.
    ///
    /// The answer comes back through the plugin's own table, and the
    /// plugin acts on it when it arrives.
    ///
    /// This is what a question asked on the application's thread must
    /// use: the answer is delivered on that thread, and a wait for it
    /// there would wait for ever.
    fn ask_without_waiting(&self, dialog: &Dialog) -> bool;
}

/// The question that is outstanding, and the answer that comes back.
///
/// The plugin asks one question at a time: the answer carries no
/// identifier for the question it answers, so the order is what pairs
/// them. The wait ends on its own: the plugin is dropped on the
/// application's thread, and the answer can only be delivered by that
/// thread.
pub struct Asker {
    /// The lock that keeps one question outstanding at a time.
    question: Mutex<()>,
    /// The channel the answer comes back on.
    waiting: Mutex<Option<Sender<Answer>>>,
    /// Whether a question is outstanding.
    ///
    /// A question that was asked without waiting for the answer is
    /// outstanding too: the answer still belongs to it.
    outstanding: AtomicBool,
    /// Whether the plugin is stopping.
    stopping: AtomicBool,
}

impl Default for Asker {
    fn default() -> Self {
        Self {
            question: Mutex::new(()),
            waiting: Mutex::new(None),
            outstanding: AtomicBool::new(false),
            stopping: AtomicBool::new(false),
        }
    }
}

impl Asker {
    /// The asker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a question is outstanding.
    pub fn has_a_question_outstanding(&self) -> bool {
        self.outstanding.load(Ordering::SeqCst)
    }

    /// Ask, and wait for the answer.
    ///
    /// The closure shows the question and says whether it could be
    /// shown.
    pub fn ask<F>(&self, show: F) -> Option<Answer>
    where
        F: FnOnce() -> bool,
    {
        // One question at a time: the answer carries no identifier for
        // the question it answers, so the order is what pairs them.
        let _question = self.question.lock().ok()?;
        if self.stopping.load(Ordering::SeqCst) {
            return None;
        }

        let (sender, receiver) = channel();
        *self.waiting.lock().ok()? = Some(sender);
        self.outstanding.store(true, Ordering::SeqCst);
        if !show() {
            // The question could not be shown. The answer arrives on
            // the application's thread, and it is dropped: there is no
            // question left to answer.
            let mut waiting = self.waiting.lock().ok()?;
            *waiting = None;
            return None;
        }

        // The wait ends on its own: the plugin is dropped on the
        // application's thread, and the answer can only be delivered
        // by that thread.
        loop {
            match receiver.recv_timeout(WAIT) {
                Ok(answer) => return Some(answer),
                Err(RecvTimeoutError::Timeout) => {
                    if self.stopping.load(Ordering::SeqCst) {
                        self.outstanding.store(false, Ordering::SeqCst);
                        return None;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => {
                    self.outstanding.store(false, Ordering::SeqCst);
                    return None;
                }
            }
        }
    }

    /// Ask, and do not wait for the answer.
    ///
    /// The closure shows the question and says whether it could be
    /// shown.
    ///
    /// The question is outstanding until the answer comes back, so
    /// that the plugin asks one question at a time.
    pub fn ask_without_waiting<F>(&self, show: F) -> bool
    where
        F: FnOnce() -> bool,
    {
        if self.stopping.load(Ordering::SeqCst) {
            return false;
        }
        if self.has_a_question_outstanding() {
            // One question at a time: the answer carries no identifier
            // for the question it answers, so the order is what pairs
            // them.
            return false;
        }
        self.outstanding.store(true, Ordering::SeqCst);
        if !show() {
            self.outstanding.store(false, Ordering::SeqCst);
            return false;
        }
        true
    }

    /// The answer the user gave.
    pub fn answer(&self, accepted: bool, values: Vec<String>) {
        let answer = Answer { accepted, values };
        self.outstanding.store(false, Ordering::SeqCst);
        let waiting = self.waiting.lock().expect("the waiting question").take();
        if let Some(sender) = waiting {
            let _ = sender.send(answer);
        }
    }

    /// Give up the wait for an answer.
    pub fn stop(&self) {
        self.stopping.store(true, Ordering::SeqCst);
    }
}

/// The user, as the test says.
///
/// The stub answers the questions with the answers it was given, one
/// answer for each question, in the order the questions are asked. A
/// question it has no answer for is answered with the last answer it
/// was given.
#[derive(Debug, Default)]
pub struct StubUser {
    /// The answers the stub gives.
    answers: Mutex<std::collections::VecDeque<Answer>>,
    /// The questions the stub was asked.
    asked: Mutex<Vec<Dialog>>,
}

impl StubUser {
    /// A user that answers every question with the answer given.
    pub fn answering(answer: Answer) -> Self {
        Self::answering_in_order(vec![answer])
    }

    /// A user that answers the questions with the answers given, one
    /// answer for each question, in the order the questions are asked.
    ///
    /// A question the stub has no answer for is answered with the
    /// last answer it was given.
    pub fn answering_in_order(answers: Vec<Answer>) -> Self {
        Self {
            answers: Mutex::new(answers.into()),
            asked: Mutex::new(Vec::new()),
        }
    }

    /// A user that accepts every question, with the values given.
    pub fn accepting(values: Vec<String>) -> Self {
        Self::answering(Answer::accepted(values))
    }

    /// A user that refuses every question.
    pub fn refusing() -> Self {
        Self::answering(Answer::refused())
    }

    /// The questions the user was asked.
    pub fn asked(&self) -> Vec<Dialog> {
        self.asked.lock().expect("the questions").clone()
    }
}

impl User for StubUser {
    fn ask(&self, dialog: &Dialog) -> Option<Answer> {
        self.asked
            .lock()
            .expect("the questions")
            .push(dialog.clone());
        let mut answers = self.answers.lock().expect("the answers");
        if answers.len() > 1 {
            return answers.pop_front();
        }
        // The last answer is the answer for every question that is
        // left.
        answers.back().cloned()
    }

    fn ask_without_waiting(&self, dialog: &Dialog) -> bool {
        self.asked
            .lock()
            .expect("the questions")
            .push(dialog.clone());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stub_answers_as_it_is_told() {
        let user = StubUser::accepting(vec!["true".into()]);
        let answer = user
            .ask(&Dialog::new("A question"))
            .expect("the user answered");
        assert!(answer.accepted);
        assert_eq!(answer.value(0), Some("true"));
        assert_eq!(user.asked().len(), 1);
    }

    #[test]
    fn the_stub_can_refuse() {
        let user = StubUser::refusing();
        let answer = user
            .ask(&Dialog::new("A question"))
            .expect("the user answered");
        assert!(!answer.accepted);
    }
}
