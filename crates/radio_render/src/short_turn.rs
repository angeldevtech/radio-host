use crate::{
    Result, ScriptTooLong, SilenceOptions, TruncatedTake, audio, check_take, moss, silence,
};

pub(crate) const MIN_SECONDS: f64 = 0.24;
pub(crate) const MAX_SECONDS: f64 = 3.0;
// Three codec frames (240 ms) fit the duration window. On a retake allow four
// frames before EOS to give an immediate stop a chance to produce speech.
const RETRY_MIN_FRAMES: u32 = 4;

pub(crate) fn is_short(line: &str) -> bool {
    line.chars().count() <= 30
        && line.split_whitespace().count() <= 3
        && line.chars().any(char::is_alphanumeric)
}

pub(crate) fn is_pause(parts: &[String]) -> bool {
    matches!(parts, [line] if matches!(line.as_str(), "..." | "…"))
}

pub(crate) fn synthesize(
    line: &str,
    lang: &str,
    take: moss::Take,
    settings: SilenceOptions,
    mut generate: impl FnMut(&str, moss::Take, u32) -> Result<Vec<f32>>,
    mut verify: Option<impl FnMut(&[f32]) -> Result<bool>>,
) -> Result<Vec<f32>> {
    let alternate = take.alternate();
    let mut direct = |take, minimum| {
        let samples = generate(line, take, minimum)?;
        match check_take(samples.clone(), line, settings, true) {
            Err(error) if error.is::<ScriptTooLong>() => {
                if let Some(verify) = verify.as_mut()
                    && let Some(prefix) = verified_cut(&samples, line, settings, verify)?
                {
                    eprintln!("MOSS short turn {line:?}: kept verified read after trimming");
                    return Ok(prefix);
                }
                Err(error)
            }
            result => result,
        }
    };
    match direct(take, 0) {
        Err(error) if retryable(error.as_ref()) => {}
        result => return result,
    }
    let error = match direct(alternate, RETRY_MIN_FRAMES) {
        Err(error) if retryable(error.as_ref()) => error,
        result => return result,
    };

    if let (Some(verify), Some(carrier)) = (verify.as_mut(), carrier_prompt(line, lang)) {
        let samples = generate(&carrier, alternate, RETRY_MIN_FRAMES)?;
        if let Some(prefix) = verified_cut(&samples, line, settings, verify)? {
            eprintln!("MOSS short turn {line:?}: kept verified read from carrier prompt");
            return Ok(prefix);
        }
        return Err(format!("{error}. Carrier prompt had no verified cut").into());
    }
    Err(error)
}

fn retryable(error: &(dyn std::error::Error + 'static)) -> bool {
    error.is::<audio::InaudibleWav>()
        || error.is::<TruncatedTake>()
        || error.is::<ScriptTooLong>()
        || error.is::<moss::FrameLimit>()
}

fn verified_cut(
    samples: &[f32],
    line: &str,
    settings: SilenceOptions,
    verify: &mut impl FnMut(&[f32]) -> Result<bool>,
) -> Result<Option<Vec<f32>>> {
    let detection = SilenceOptions {
        relative_db: settings.relative_db.max(-30),
        ..settings
    };
    let first = silence::first_block(samples, detection);
    // A short read can contain more than one speech block. The carrier may
    // also be silent. Try the whole read with only its quiet gaps removed.
    let trimmed = silence::trim(samples, detection);
    let shortened = (trimmed.len() < samples.len()).then_some(trimmed);
    for cut in first.into_iter().chain(shortened) {
        if let Ok(read) = check_take(cut, line, settings, true)
            && verify(&read)?
        {
            return Ok(Some(read));
        }
    }
    Ok(None)
}

fn carrier_prompt(line: &str, lang: &str) -> Option<String> {
    let carrier = match lang {
        "en" => "The light is on.",
        "es" => "La luz está encendida.",
        _ => return None,
    };
    let stop = if line.ends_with(['.', '!', '?', '…']) {
        ""
    } else {
        "."
    };
    Some(format!("{line}{stop}\n{carrier}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::silence::tests::{silence as quiet, tone};
    use moss::Take;

    #[test]
    fn short_reads_use_an_absolute_window_and_require_audible_audio() {
        let settings = SilenceOptions::default();
        assert!(is_short("¿Y tú?"));
        assert!(!is_short("Do you hear me?"));
        assert!(!is_short("electroencefalografista larguísimo"));
        assert!(is_pause(&["...".into()]));
        assert!(is_pause(&["…".into()]));
        assert!(!is_pause(&["Wait...".into()]));
        assert!(!is_short("..."));
        for ms in [240, 3_000] {
            assert!(check_take(tone(ms, 0.3), "Yeah.", settings, true).is_ok());
        }
        for ms in [230, 3_010] {
            assert!(check_take(tone(ms, 0.3), "Yeah.", settings, true).is_err());
        }
        assert!(
            check_take(quiet(600), "Yeah.", settings, true)
                .unwrap_err()
                .is::<audio::InaudibleWav>()
        );
        assert!(check_take(tone(240, 0.3), "Yeah.", settings, false).is_err());
    }

    #[test]
    fn no_speech_retries_the_same_words_with_different_sampling() {
        let mut calls = Vec::new();
        let speech = synthesize(
            "Nah.",
            "en",
            Take::Standard,
            SilenceOptions::default(),
            |line, take, minimum| {
                calls.push((line.to_owned(), take.label(), minimum));
                if take == Take::Standard {
                    Err(audio::InaudibleWav.into())
                } else {
                    Ok(tone(400, 0.3))
                }
            },
            None::<fn(&[f32]) -> Result<bool>>,
        )
        .unwrap();
        assert_eq!(
            calls,
            [
                ("Nah.".into(), "initial", 0),
                ("Nah.".into(), "final retry", 4)
            ]
        );
        assert_eq!(speech, tone(400, 0.3));
    }

    #[test]
    fn runaway_keeps_only_a_verified_initial_block() {
        let runaway = [tone(400, 0.3), quiet(300), tone(3_000, 0.3)].concat();
        let settings = SilenceOptions::default();
        let result = synthesize(
            "Wait—",
            "en",
            Take::Standard,
            settings,
            |line, _, _| {
                assert_eq!(line, "Wait—");
                Ok(runaway.clone())
            },
            Some(|first: &[f32]| Ok(silence::stats(first, settings).duration_ms == 460)),
        )
        .unwrap();
        assert_eq!(silence::stats(&result, settings).duration_ms, 460);

        assert!(
            verified_cut(&runaway, "Wait—", settings, &mut |_| Ok(false))
                .unwrap()
                .is_none()
        );
        assert!(
            verified_cut(&tone(4_000, 0.3), "Wait—", settings, &mut |_| {
                panic!("a continuous take has no safe cut")
            })
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn verifies_all_words_after_trimming_a_short_read_with_two_blocks() {
        let samples = [
            tone(850, 0.006),
            tone(500, 0.3),
            tone(1_000, 0.006),
            tone(700, 0.3),
            tone(900, 0.006),
        ]
        .concat();
        let settings = SilenceOptions::default();
        let read = verified_cut(&samples, "Rent. Whole year.", settings, &mut |cut| {
            Ok(silence::stats(cut, settings).duration_ms == 1_670)
        })
        .unwrap()
        .unwrap();
        assert_eq!(silence::stats(&read, settings).duration_ms, 1_670);
    }

    #[test]
    fn carrier_is_a_last_resort_and_requires_the_same_verified_boundary() {
        let mut calls = Vec::new();
        let settings = SilenceOptions::default();
        let result = synthesize(
            "¿Y tú?",
            "es",
            Take::Standard,
            settings,
            |line, _, _| {
                calls.push(line.to_owned());
                if line == "¿Y tú?" {
                    return Err(audio::InaudibleWav.into());
                }
                Ok([tone(500, 0.3), quiet(350), tone(1_500, 0.3)].concat())
            },
            Some(|first: &[f32]| Ok(silence::stats(first, settings).duration_ms == 560)),
        )
        .unwrap();
        assert_eq!(
            calls,
            ["¿Y tú?", "¿Y tú?", "¿Y tú?\nLa luz está encendida."]
        );
        assert_eq!(silence::stats(&result, settings).duration_ms, 560);
    }
}
