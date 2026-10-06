use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use jiff::{Timestamp, Unit, Zoned, ZonedDifference};

const COUNTDOWN_SCSS: Asset = asset!("/assets/styles/countdown.scss");

/// Time left until the target, broken down into calendar units.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct TimeLeft {
    months: i64,
    days: i64,
    hours: i64,
    minutes: i64,
    seconds: i64,
}

/// Calendar-aware time left until `target`, or `None` once it has passed.
///
/// Months are real calendar months (so "1 month" from 18 Feb is 18 Mar, not a
/// flat 30 days) and DST changes in the target's time zone are accounted for.
fn time_left(target: &Zoned) -> Option<TimeLeft> {
    let now = Timestamp::now().to_zoned(target.time_zone().clone());
    if now >= *target {
        return None;
    }
    let span = now
        .until(
            ZonedDifference::new(target)
                .largest(Unit::Month)
                .smallest(Unit::Second),
        )
        .ok()?;
    Some(TimeLeft {
        months: span.get_months() as i64,
        days: span.get_days() as i64,
        hours: span.get_hours() as i64,
        minutes: span.get_minutes(),
        seconds: span.get_seconds(),
    })
}

/// Countdown with months, days, hours, minutes and seconds.
///
/// `target` is a [`Zoned`] datetime, so every visitor sees the same countdown
/// regardless of their own time zone. It is read once on mount.
#[component]
pub fn Countdown(
    target: &'static Zoned,
    #[props(default = "Temps restant".to_string())] label: String,
    #[props(default = "Ja hi som!".to_string())] finished_text: String,
) -> Element {
    // Computed during render too, so the server-rendered HTML already
    // contains a sensible value instead of zeros.
    let mut left = use_signal({
        let target = target.clone();
        move || time_left(&target)
    });

    // Effects only run in the browser, so the timer never runs during SSR.
    use_effect(move || {
        let target = target.clone();
        spawn(async move {
            loop {
                // Sleep until the next whole second so the display ticks in
                // step with the clock instead of drifting.
                let into_second = Timestamp::now().as_millisecond().rem_euclid(1000) as u32;
                TimeoutFuture::new(1000 - into_second).await;

                let next = time_left(&target);
                left.set(next);
                if next.is_none() {
                    break;
                }
            }
        });
    });

    rsx! {
        document::Stylesheet { href: COUNTDOWN_SCSS }

        div { class: "countdown", role: "timer", "aria-label": "{label}",
            match left() {
                Some(t) => rsx! {
                    CountdownUnit { value: t.months, one: "Mes", many: "Mesos" }
                    CountdownUnit { value: t.days, one: "Dia", many: "Dies" }
                    CountdownUnit { value: t.hours, one: "Hora", many: "Hores" }
                    CountdownUnit { value: t.minutes, one: "Minut", many: "Minuts" }
                    CountdownUnit { value: t.seconds, one: "Segon", many: "Segons" }
                },
                None => rsx! {
                    p { class: "countdown__done", "{finished_text}" }
                },
            }
        }
    }
}

#[component]
fn CountdownUnit(value: i64, one: &'static str, many: &'static str) -> Element {
    let label = if value == 1 { one } else { many };
    rsx! {
        div { class: "countdown__unit",
            span { class: "countdown__value", "{value:02}" }
            span { class: "countdown__label", "{label}" }
        }
    }
}
