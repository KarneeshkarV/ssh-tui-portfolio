use std::collections::VecDeque;

#[cfg(not(feature = "color-eyre"))]
use std::io::Result;

#[cfg(feature = "color-eyre")]
use color_eyre::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use rand::distr::{Distribution, Uniform};
use ratatui::{DefaultTerminal, Frame, prelude::*};
mod screens;
use screens::intro_screen::ASCII_FRAMES;

enum ScreenWidget<'a> {
    Intro(screens::intro_screen::IntroScreenWidget),
    First(screens::first_screen::FirstScreenWidget),
    Second(screens::second_screen::SecondScreenWidget),
    Third(screens::third_screen::SparkWidget<'a>),
}

impl ratatui::widgets::Widget for ScreenWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self {
            ScreenWidget::Intro(widget) => widget.render(area, buf),
            ScreenWidget::First(widget) => widget.render(area, buf),
            ScreenWidget::Second(widget) => widget.render(area, buf),
            ScreenWidget::Third(widget) => widget.render(area, buf),
        }
    }
}

fn main() -> Result<()> {
    #[cfg(feature = "color-eyre")]
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal);
    ratatui::restore();
    result
}

#[derive(Debug, Default, PartialEq)]
enum State {
    #[default]
    Intro,
    First,
    Second,
    Third,
}
/// The main application which holds the state and logic of the application.
#[derive(Debug, Default)]
pub struct App {
    /// Is the application running?
    running: bool,
    call_sign: &'static str,
    screen: State,
    /// Data for third screen sparklines
    spark_data: [VecDeque<u64>; 3],
    /// Current frame index for intro ASCII animation
    intro_frame_index: usize,
    /// Tick accumulator to pace intro animation
    intro_tick: u8,
    /// Global monotonic tick counter
    global_tick: u64,
    /// Tick value when the current screen was entered
    screen_entered_tick: Option<u64>,
}
const SAMPLE_COUNT: usize = 100;
const PRIMARY_CALL_SIGN: &str = "Karneeshkar V";
const SECONDARY_CALL_SIGN: &str = "Veera";
impl App {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let dist = Uniform::new(0, 100).unwrap();
        Self {
            spark_data: std::array::from_fn(|_| {
                (0..SAMPLE_COUNT).map(|_| dist.sample(&mut rng)).collect()
            }),
            call_sign: PRIMARY_CALL_SIGN,
            ..Self::default()
        }
    }

    /// Run the application's main loop.
    pub fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        self.running = true;
        let tick_rate = std::time::Duration::from_millis(200);
        terminal.draw(|frame| self.render(frame))?;
        while self.running {
            let redraw = if event::poll(tick_rate)? {
                self.handle_event(event::read()?)
            } else {
                self.on_tick()
            };
            if redraw {
                terminal.draw(|frame| self.render(frame))?;
            }
        }
        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        let (page, total) = self.screen_index();
        let screen_tick = self.screen_tick();
        let global_tick = self.global_tick;

        // 1-frame blank wipe on screen transition
        if self.screen_entered_tick == Some(self.global_tick) {
            let area = frame.area();
            frame.buffer_mut().set_style(
                area,
                Style::new()
                    .bg(screens::theme::BG_CANVAS)
                    .fg(screens::theme::BG_CANVAS),
            );
            return;
        }

        let widget = match self.screen {
            State::Intro => ScreenWidget::Intro(screens::intro_screen::intro_screen(
                ASCII_FRAMES[self.intro_frame_index],
                page,
                total,
                screen_tick,
                global_tick,
            )),
            State::First => ScreenWidget::First(screens::first_screen::first_screen(
                self.call_sign,
                page,
                total,
                screen_tick,
            )),
            State::Second => ScreenWidget::Second(screens::second_screen::second_screen(
                self.call_sign,
                page,
                total,
                screen_tick,
                global_tick,
            )),
            State::Third => ScreenWidget::Third(screens::third_screen::third_screen_from(
                &self.spark_data,
                page,
                total,
                screen_tick,
                global_tick,
            )),
        };

        frame.render_widget(widget, frame.area());
    }

    /// Return whether the event changed the visible screen.
    fn handle_event(&mut self, event: Event) -> bool {
        let Event::Key(key) = event else {
            return matches!(event, Event::Resize(..) | Event::FocusGained);
        };
        if key.kind != KeyEventKind::Press {
            return false;
        }
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => {
                self.running = false;
                return false;
            }
            (_, KeyCode::Char('[')) => return self.set_call_sign(PRIMARY_CALL_SIGN),
            (_, KeyCode::Char(']')) => return self.set_call_sign(SECONDARY_CALL_SIGN),
            (_, KeyCode::Char('n')) => self.next_screen(),
            (_, KeyCode::Char('p')) => self.previous_screen(),
            _ => return false,
        }
        true
    }

    fn next_screen(&mut self) {
        self.screen = match self.screen {
            State::Intro => State::First,
            State::First => State::Second,
            State::Second => State::Third,
            State::Third => State::First,
        };
        self.screen_entered_tick = Some(self.global_tick);
    }

    fn previous_screen(&mut self) {
        self.screen = match self.screen {
            State::Intro => State::Third,
            State::First => State::Intro,
            State::Second => State::First,
            State::Third => State::Second,
        };
        self.screen_entered_tick = Some(self.global_tick);
    }
    fn screen_index(&self) -> (usize, usize) {
        let page = match self.screen {
            State::Intro => 1,
            State::First => 2,
            State::Second => 3,
            State::Third => 4,
        };
        (page, 4)
    }

    fn set_call_sign(&mut self, next: &'static str) -> bool {
        let changed = self.call_sign != next;
        self.call_sign = next;
        changed && matches!(self.screen, State::First | State::Second)
    }

    /// How many ticks have elapsed since the current screen was entered.
    fn screen_tick(&self) -> u64 {
        self.global_tick
            .wrapping_sub(self.screen_entered_tick.unwrap_or(0))
    }

    /// Advance all signals, even when the visible page is static.
    fn on_tick(&mut self) -> bool {
        self.global_tick = self.global_tick.wrapping_add(1);
        self.update_spark_data();
        self.update_intro_animation();
        self.screen != State::First || screens::first_screen::changes_on_tick(self.screen_tick())
    }

    /// Append a new sample to each sparkline and keep a fixed history length
    fn update_spark_data(&mut self) {
        let mut rng = rand::rng();
        let dist = Uniform::new(0, 100).unwrap();
        for series in &mut self.spark_data {
            series.pop_front();
            series.push_back(dist.sample(&mut rng));
        }
    }

    fn update_intro_animation(&mut self) {
        let frame_count = ASCII_FRAMES.len();
        if frame_count <= 1 {
            return;
        }

        if self.screen != State::Intro {
            self.intro_tick = 0;
            self.intro_frame_index %= frame_count;
            return;
        }

        self.intro_tick = self.intro_tick.saturating_add(1);
        if self.intro_tick >= 4 {
            self.intro_tick = 0;
            self.intro_frame_index = (self.intro_frame_index + 1) % frame_count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use ratatui::backend::TestBackend;

    fn press(ch: char) -> Event {
        Event::Key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE))
    }

    #[test]
    fn startup_draws_immediately_and_navigation_still_wipes() {
        let mut app = App::new();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        let mut frame = |app: &App| -> String {
            terminal.draw(|f| app.render(f)).unwrap();
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect()
        };
        assert!(frame(&app).contains("session active"));
        for tick in 1..=8 {
            assert!(app.on_tick());
            assert_eq!(frame(&app).contains("Focus Areas"), tick == 8);
        }
        assert!(app.handle_event(press('n')));
        assert!(frame(&app).trim().is_empty());
        assert!(app.on_tick());
        assert!(frame(&app).contains("Welcome Aboard"));
    }

    #[test]
    fn skipped_profile_frames_are_identical_and_input_still_invalidates() {
        let mut app = App::new();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        app.next_screen();
        terminal.draw(|frame| app.render(frame)).unwrap();
        for tick in 1..=20 {
            let previous = terminal.backend().buffer().clone();
            let redraw = app.on_tick();
            terminal.draw(|frame| app.render(frame)).unwrap();
            if !redraw {
                assert_eq!(terminal.backend().buffer(), &previous, "tick {tick}");
            }
            assert_eq!(redraw, matches!(tick, 1 | 2 | 6..=15));
        }
        assert!(app.handle_event(Event::Resize(80, 24)));
        assert!(app.handle_event(press(']')));
        assert!(!app.handle_event(press(']')));
        assert!(!app.handle_event(press('x')));
        assert!(app.handle_event(press('n')));
        for _ in 0..25 {
            assert!(app.on_tick());
        }
    }

    #[test]
    fn hidden_signals_advance_in_order_without_growing() {
        let mut app = App::new();
        app.next_screen();
        for _ in 0..SAMPLE_COUNT * 2 {
            let before = app.spark_data.clone();
            app.on_tick();
            for (old, new) in before.iter().zip(&app.spark_data) {
                assert_eq!(new.len(), SAMPLE_COUNT);
                assert_eq!(new.capacity(), old.capacity());
                assert!(old.iter().skip(1).eq(new.iter().take(SAMPLE_COUNT - 1)));
            }
        }
        app.next_screen();
        app.next_screen();
        assert!(app.on_tick());
    }
}
