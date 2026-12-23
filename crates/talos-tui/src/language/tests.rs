use super::*;
use crossterm::event::KeyEvent;
use ratatui::layout::Size;
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

fn press(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn digits(panel: &mut Panel, value: &str) {
    for c in value.chars() {
        panel.input(&press(KeyCode::Char(c)));
    }
}

#[test]
fn only_a_complete_display_and_a_separate_live_enter_can_confirm() -> io::Result<()> {
    for action in [Choice::Review, Choice::Install, Choice::ConfirmDisable] {
        let (reply, mut answer) = oneshot::channel();
        let page = Page {
            text: "long private line\n".repeat(32),
            choices: vec![action],
            reply: Some(reply),
        };
        let mut terminal = TerminalSession::test_instance();
        let mut panel = Panel {
            job: Some(Request {
                pages: mpsc::unbounded_channel().1,
                current: Box::new(|| true),
                cancel: Box::new(|| {}),
            }),
            screen: Some(Screen::new(page)),
            handler: None,
            interrupted: false,
        };
        let code = panel.screen.as_ref().expect("screen").review.code.clone();
        for size in [Size::new(28, 3), Size::new(80, 24)] {
            terminal.set_test_size(size);
            panel.draw(&mut terminal)?;
            digits(&mut panel, &code);
            panel.input(&press(KeyCode::Enter));
            assert!(matches!(
                answer.try_recv(),
                Err(oneshot::error::TryRecvError::Empty)
            ));
        }
        panel.input(&press(KeyCode::PageDown));
        panel.draw(&mut terminal)?;
        panel.input(&Event::Paste(code.clone()));
        panel.input(&press(KeyCode::Enter));
        panel.draw(&mut terminal)?;
        digits(&mut panel, &code);
        // A queued Enter in the same input batch has not seen the new frame.
        panel.input(&press(KeyCode::Enter));
        panel.draw(&mut terminal)?;
        panel.input(&press(KeyCode::Enter));
        assert!(matches!(
            answer.try_recv(),
            Err(oneshot::error::TryRecvError::Empty)
        ));
        digits(&mut panel, &code);
        panel.draw(&mut terminal)?;
        panel.input(&Event::Key(KeyEvent::new_with_kind(
            KeyCode::Enter,
            KeyModifiers::NONE,
            KeyEventKind::Repeat,
        )));
        assert!(matches!(
            answer.try_recv(),
            Err(oneshot::error::TryRecvError::Empty)
        ));
        panel.input(&press(KeyCode::Enter));
        assert_eq!(answer.try_recv(), Ok(action));
        assert!(panel.screen.is_none());
    }
    Ok(())
}

#[tokio::test]
async fn coalesced_request_drops_its_reply_on_retirement() {
    let live = Arc::new(AtomicBool::new(true));
    let count = Arc::new(AtomicUsize::new(0));
    let mut panel = Panel::default();
    let (reply, answer) = oneshot::channel();
    let mut reply = Some(reply);
    let calls = count.clone();
    let current = live.clone();
    panel.handler = Some(Box::new(move |name, retry| {
        assert_eq!((name, retry), ("rust", false));
        calls.fetch_add(1, Ordering::SeqCst);
        let (tx, pages) = mpsc::unbounded_channel();
        tx.send(Page {
            text: "private".into(),
            choices: vec![Choice::Review],
            reply: reply.take(),
        })
        .expect("enqueue");
        let valid = current.clone();
        Request {
            pages,
            current: Box::new(move || valid.load(Ordering::SeqCst)),
            cancel: Box::new(|| {}),
        }
    }));
    assert!(!panel.start("/languages rust"));
    assert!(panel.start("/language rust"));
    assert!(panel.start("/language rust"));
    panel.changed().await;
    assert_eq!(count.load(Ordering::SeqCst), 1);
    live.store(false, Ordering::SeqCst);
    panel.input(&press(KeyCode::Enter));
    assert!(answer.await.is_err());
    assert!(panel.active());
    panel.input(&press(KeyCode::Esc));
    assert!(!panel.active());
}
