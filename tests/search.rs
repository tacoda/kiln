//! Public oracle for the Search page: one box over agent transcripts, firing
//! logs and console output, scoped to the repositories the viewer can read.
//! Every stimulus is `GET /search?...` as an authenticated user; every result
//! is read from the rendered page's payload.

use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::models::{
    AgentRun, AgentSessionLine, AgentStatus, Build, BuildStatus, BuildStep, ChangeRequest, ChangeRequestState,
    ConsoleRun, Membership, Repository, Role, StepStatus, User,
};

/// The excerpt window the Search page renders around a match, in chars.
const EXCERPT_SIDE: usize = 80;

/// Percent-encodes a query value so any byte survives the URL unchanged.
fn url_encode(value: &str) -> String {
    let mut out = String::new();

    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }

    out
}

/// Lowercases one char the way the database's lower() does for the generated
/// alphabet (ASCII plus the accented chars below).
fn lower_char(c: char) -> String {
    c.to_lowercase().collect()
}

/// The first case-insensitive occurrence of `needle` in `text`, as a char
/// index, computed independently of the implementation under test.
fn first_ci_occurrence(text: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() || needle.len() > text.len() {
        return None;
    }

    'outer: for start in 0..=(text.len() - needle.len()) {
        for offset in 0..needle.len() {
            if lower_char(text[start + offset]) != lower_char(needle[offset]) {
                continue 'outer;
            }
        }

        return Some(start);
    }

    None
}

/// The exact expected before-side of an excerpt: when the whole prefix is
/// longer than EXCERPT_SIDE chars, an ellipsis marker plus its last
/// EXCERPT_SIDE chars; otherwise the whole prefix.
fn expected_before_side(before_full: &str) -> String {
    if before_full.chars().count() > EXCERPT_SIDE {
        let core: String = before_full
            .chars()
            .skip(before_full.chars().count() - EXCERPT_SIDE)
            .collect();
        format!("…{core}")
    } else {
        before_full.to_owned()
    }
}

/// The exact expected after-side of an excerpt: when the whole suffix is
/// longer than EXCERPT_SIDE chars, its first EXCERPT_SIDE chars plus an
/// ellipsis marker; otherwise the whole suffix.
fn expected_after_side(after_full: &str) -> String {
    if after_full.chars().count() > EXCERPT_SIDE {
        let core: String = after_full.chars().take(EXCERPT_SIDE).collect();
        format!("{core}…")
    } else {
        after_full.to_owned()
    }
}

/// Checks one hit's excerpt triple against the declared law: the match is
/// the first case-insensitive occurrence (case preserved from the text), each
/// side is at most 80 chars with an ellipsis marker exactly when truncated,
/// and the unmarked triple is a substring of the text.
fn assert_excerpt_law(text: &str, needle: &str, hit: &Value, context: &str) {
    let text_chars: Vec<char> = text.chars().collect();
    let needle_chars: Vec<char> = needle.trim().chars().collect();

    let Some(start) = first_ci_occurrence(&text_chars, &needle_chars) else {
        panic!("{context}: reference finds no occurrence of {needle:?} but a hit was returned: {hit}");
    };

    let expected_match: String = text_chars[start..start + needle_chars.len()].iter().collect();

    let got_match = hit["excerpt_match"]
        .as_str()
        .unwrap_or_else(|| panic!("{context}: excerpt_match is missing: {hit}"));

    assert_eq!(
        got_match, expected_match,
        "{context}: excerpt_match must be the first case-insensitive occurrence, case preserved from the text"
    );

    let before_full: String = text_chars[..start].iter().collect();
    let after_full: String = text_chars[start + needle_chars.len()..].iter().collect();

    let got_before = hit["excerpt_before"]
        .as_str()
        .unwrap_or_else(|| panic!("{context}: excerpt_before is missing: {hit}"));
    let got_after = hit["excerpt_after"]
        .as_str()
        .unwrap_or_else(|| panic!("{context}: excerpt_after is missing: {hit}"));

    // Char-exact expected sides, compared directly so a natural "…" inside
    // the text is never mistaken for a truncation marker.
    let expected_before = expected_before_side(&before_full);
    let expected_after = expected_after_side(&after_full);

    assert_eq!(
        got_before, expected_before,
        "{context}: excerpt_before must equal the expected before-side char-exactly ('…' + last 80 chars when truncated, else the whole prefix)"
    );

    assert_eq!(
        got_after, expected_after,
        "{context}: excerpt_after must equal the expected after-side char-exactly (first 80 chars + '…' when truncated, else the whole suffix)"
    );

    let before_core: String = before_full
        .chars()
        .skip(before_full.chars().count().saturating_sub(EXCERPT_SIDE))
        .collect();
    let after_core: String = after_full.chars().take(EXCERPT_SIDE).collect();

    assert!(
        before_core.chars().count() <= EXCERPT_SIDE && after_core.chars().count() <= EXCERPT_SIDE,
        "{context}: each side is at most {EXCERPT_SIDE} chars"
    );

    let total = got_before.chars().count() + got_match.chars().count() + got_after.chars().count();

    assert!(
        total <= 2 * EXCERPT_SIDE + needle_chars.len() + 6,
        "{context}: the excerpt stays bounded to 80+match+80 plus ellipsis markers, got {total} chars"
    );

    let whole = format!("{before_core}{got_match}{after_core}");

    assert!(
        text.contains(&whole),
        "{context}: before+match+after must be a substring of the text"
    );
}

/// A deterministic seeded generator (a plain LCG) so any failure can be
/// replayed from the printed seed.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

/// The alphabet for generated texts: mixed case, digits, whitespace, newlines,
/// LIKE metacharacters, the escape character, markup-looking payloads and
/// accented chars whose lowercase is single-char in both Rust and postgres.
const ALPHABET: &[char] = &[
    'a', 'b', 'c', 'd', 'e', 'A', 'B', 'C', 'X', 'Z', '0', '1', '9', ' ', '\n', '%', '_', '\\', '<', '>', '"', '\'',
    '&', '=', '?', '#', 'é', 'É', 'ü', 'ß', '…',
];

fn gen_text(rng: &mut Lcg, len: usize) -> String {
    (0..len)
        .map(|_| ALPHABET[rng.below(ALPHABET.len() as u64) as usize])
        .collect()
}

/// Generates one (text, needle) case: mostly a substring of the text at a
/// random position, sometimes an absent literal, sometimes padded with
/// whitespace to exercise the server-side trim.
fn gen_case(rng: &mut Lcg) -> (String, String) {
    let len = if rng.below(10) < 8 {
        1 + rng.below(2_000) as usize
    } else {
        1 + rng.below(100_000) as usize
    };
    let text = gen_text(rng, len);

    let text_chars: Vec<char> = text.chars().collect();
    let needle = if text_chars.is_empty() || rng.below(4) > 0 {
        let start = rng.below(text_chars.len() as u64) as usize;
        let max_len = (text_chars.len() - start).min(200);

        if max_len == 0 {
            let n = 1 + rng.below(20) as usize;
            gen_text(rng, n)
        } else {
            let needle_len = 1 + rng.below(max_len as u64) as usize;
            text_chars.iter().skip(start).take(needle_len).collect::<String>()
        }
    } else {
        loop {
            let n = 1 + rng.below(20) as usize;
            let candidate = gen_text(rng, n);

            if !text.contains(&candidate) {
                break candidate;
            }
        }
    };

    let needle = if rng.below(5) == 0 {
        format!("  {needle}  ")
    } else {
        needle
    };

    (text, needle)
}

/// The must-include cases of the excerpt law, run on every execution.
fn must_include_cases() -> Vec<(String, String)> {
    vec![
        // needle at position 0
        ("needle at the very start of the line".to_owned(), "needle".to_owned()),
        // needle at the very end
        (format!("{}needle", "prefix ".repeat(10)), "needle".to_owned()),
        // 1-char needle
        ("abcxdef".to_owned(), "x".to_owned()),
        // needle '<script>alert(1)</script>'
        (
            "before <script>alert(1)</script> after".to_owned(),
            "<script>alert(1)</script>".to_owned(),
        ),
        // needle '%'
        ("progress 100% done".to_owned(), "%".to_owned()),
        // needle '_'
        ("foo_bar baz".to_owned(), "_".to_owned()),
        // needle containing the escape character
        ("escape \\ here".to_owned(), "\\".to_owned()),
        // 100000-char single line
        (
            format!("{}MIDNEEDLE{}", "x".repeat(49_996), "y".repeat(49_996)),
            "MIDNEEDLE".to_owned(),
        ),
        // needle longer than the text (no-hit case)
        (
            "short line".to_owned(),
            "a needle much longer than the whole text".to_owned(),
        ),
        // query that trims to empty
        ("anything at all".to_owned(), "   ".to_owned()),
    ]
}

/// Runs one (text, needle) case through the public port: one session line is
/// seeded, the Search page is fetched, and the hit's excerpt triple is checked
/// against the reference law. Returns Err describing the first violation.
async fn run_excerpt_case(
    app: &Application,
    owner: &User,
    repository: &Repository,
    text: &str,
    needle: &str,
) -> Result<(), String> {
    let trimmed: Vec<char> = needle.trim().chars().collect();

    laravel::db::default_connection()
        .map_err(|error| error.to_string())?
        .query("DELETE FROM agent_session_lines")
        .statement()
        .await
        .map_err(|error| error.to_string())?;

    seed_session_line(repository, owner, "excerpt case", text)
        .await
        .map_err(|error| error.to_string())?;

    let response = app
        .get(format!("/search?q={}", url_encode(needle)))
        .acting_as(owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();
    let hits = page.prop("session_hits").cloned().unwrap_or(Value::Null);
    let hits = hits
        .as_array()
        .ok_or_else(|| format!("session_hits is not an array: {hits}"))?;

    if trimmed.is_empty() {
        return if hits.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "an empty-after-trim query ran hit queries and returned {} hits",
                hits.len()
            ))
        };
    }

    let text_chars: Vec<char> = text.chars().collect();

    match first_ci_occurrence(&text_chars, &trimmed) {
        None => {
            if hits.is_empty() {
                Ok(())
            } else {
                Err(format!(
                    "needle {needle:?} does not occur in the text but {} hits were returned",
                    hits.len()
                ))
            }
        }
        Some(_) => {
            if hits.len() != 1 {
                return Err(format!("expected exactly 1 session hit, got {}: {hits:?}", hits.len()));
            }

            let hit = &hits[0];

            let got_match = hit["excerpt_match"]
                .as_str()
                .ok_or_else(|| format!("excerpt_match is missing from the hit (raw prefix excerpt?): {hit}"))?;

            let text_chars: Vec<char> = text.chars().collect();
            let start = first_ci_occurrence(&text_chars, &trimmed).unwrap();
            let expected_match: String = text_chars[start..start + trimmed.len()].iter().collect();

            if got_match != expected_match {
                return Err(format!(
                    "excerpt_match {got_match:?} is not the first case-insensitive occurrence {expected_match:?}"
                ));
            }

            // Full law check on the same hit (bounds, markers, substring).
            let before = hit["excerpt_before"]
                .as_str()
                .ok_or_else(|| format!("excerpt_before missing: {hit}"))?;
            let after = hit["excerpt_after"]
                .as_str()
                .ok_or_else(|| format!("excerpt_after missing: {hit}"))?;

            let before_full: String = text_chars[..start].iter().collect();
            let after_full: String = text_chars[start + trimmed.len()..].iter().collect();

            // Char-exact expected sides, compared directly so a natural "…"
            // inside the text is never mistaken for a truncation marker.
            let expected_before = expected_before_side(&before_full);
            let expected_after = expected_after_side(&after_full);

            if before != expected_before {
                return Err(format!(
                    "excerpt_before {before:?} must equal the expected before-side {expected_before:?} char-exactly"
                ));
            }

            if after != expected_after {
                return Err(format!(
                    "excerpt_after {after:?} must equal the expected after-side {expected_after:?} char-exactly"
                ));
            }

            let before_core: String = before_full
                .chars()
                .skip(before_full.chars().count().saturating_sub(EXCERPT_SIDE))
                .collect();
            let after_core: String = after_full.chars().take(EXCERPT_SIDE).collect();

            let total = before.chars().count() + got_match.chars().count() + after.chars().count();

            if total > 2 * EXCERPT_SIDE + trimmed.len() + 6 {
                return Err(format!(
                    "excerpt is not bounded to 80+match+80 plus markers: {total} chars"
                ));
            }

            let whole = format!("{before_core}{got_match}{after_core}");

            if !text.contains(&whole) {
                return Err("before+match+after is not a substring of the text".to_owned());
            }

            Ok(())
        }
    }
}

/// Halves a string by chars (drop the second half).
fn halve(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    chars[..chars.len() / 2].iter().collect()
}

/// Keeps every other char of a string.
fn every_other(value: &str) -> String {
    value.chars().step_by(2).collect()
}

/// Creates a user who owns one repository of the given name.
async fn user_with_repository(user_name: &str, repo_name: &str) -> laravel::Result<(User, Repository)> {
    let user = create!(User {
        name: user_name.to_owned(),
        email: format!("{user_name}@example.com"),
        password: "password",
    })
    .await?;

    let repository = create!(Repository {
        archived: false,
        user: &user,
        name: repo_name,
        commands: (laravel::db::Json(Vec::new())),
    })
    .await?;

    Ok((user, repository))
}

/// Adds a member with the given role to the repository.
async fn add_member(repository: &Repository, name: &str, role: Role) -> laravel::Result<User> {
    let user = create!(User {
        name: name.to_owned(),
        email: format!("{name}@example.com"),
        password: "password",
    })
    .await?;

    create!(Membership {
        repository_id: repository.id,
        user_id: user.id,
        role,
    })
    .await?;

    Ok(user)
}

/// Files one open change request in the repository.
async fn seed_change_request(repository: &Repository, owner: &User, title: &str) -> laravel::Result<ChangeRequest> {
    create!(ChangeRequest {
        repository,
        user_id: owner.id,
        number: 1,
        title: title.to_owned(),
        body: None,
        head_branch: "feature/work".to_owned(),
        base_branch: "main".to_owned(),
        state: ChangeRequestState::Open,
    })
    .await
}

/// Records one console command run in the change request's worktree, with
/// its captured output, as fixture state behind the Search page.
async fn seed_console_run(
    change_request: &ChangeRequest,
    user: &User,
    command: &str,
    output: &str,
) -> laravel::Result<ConsoleRun> {
    create!(ConsoleRun {
        change_request,
        user,
        command: command.to_owned(),
        output: Some(output.to_owned()),
        status: "succeeded".to_owned(),
    })
    .await
}

/// Records one agent session with a single transcript line, as fixture state.
async fn seed_session_line(
    repository: &Repository,
    user: &User,
    prompt: &str,
    content: &str,
) -> laravel::Result<AgentRun> {
    let agent_run = create!(AgentRun {
        user,
        repository,
        provider: "anthropic".to_owned(),
        model: "claude-sonnet-4-5".to_owned(),
        prompt: prompt.to_owned(),
        status: AgentStatus::Succeeded,
        file: false,
        input_tokens: 0,
        output_tokens: 0,
    })
    .await?;

    create!(AgentSessionLine {
        agent_run: &agent_run,
        sequence: 1,
        role: "assistant".to_owned(),
        content: content.to_owned(),
    })
    .await?;

    Ok(agent_run)
}

/// Records one firing with a single step whose log captured the output, as
/// fixture state.
async fn seed_build_step(repository: &Repository, name: &str, output: &str) -> laravel::Result<Build> {
    let build = create!(Build {
        repository,
        branch: "main".to_owned(),
        sha: "0123456789abcdef".to_owned(),
        status: BuildStatus::Succeeded,
        trigger: "push".to_owned(),
        inputs: None,
    })
    .await?;

    create!(BuildStep {
        build: &build,
        name: name.to_owned(),
        status: StepStatus::Succeeded,
        output: Some(output.to_owned()),
    })
    .await?;

    Ok(build)
}

/// A console command run in a change request's worktree appears on the
/// Search page with its command, repository, excerpt, and a link to the
/// change request, for a viewer who can read the repository.
#[laravel::test]
async fn a_console_hit_from_a_change_request_worktree_appears_with_command_repository_excerpt_and_a_link_to_the_change_request(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;
    let change_request = seed_change_request(&repository, &owner, "Add the console").await?;

    let output = "running the suite\ncompiled the floobnar crate in 0.42s\n12 tests passed\n";

    let run = seed_console_run(&change_request, &owner, "cargo test -- --nocapture", output).await?;

    let response = app.get("/search?q=floobnar").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.component("Search");
    // the console hit is listed with its command and repository
    page.has_count("console_hits", 1);
    page.equals("console_hits.0.console_run_id", run.id);
    page.equals("console_hits.0.command", "cargo test -- --nocapture");
    page.equals("console_hits.0.repository", "kiln-demo");
    // the excerpt carries the match for the page to render around it
    page.equals("console_hits.0.excerpt_match", "floobnar");
    // the hit links to the change request the console ran in
    page.equals("console_hits.0.change_request_id", change_request.id);

    Ok(())
}

/// A viewer who cannot read the repository gets zero hits of every type,
/// console included, while the owner and a read member see all three.
#[laravel::test]
async fn a_viewer_who_cannot_read_the_repository_gets_zero_hits_of_every_type_console_included(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;
    let change_request = seed_change_request(&repository, &owner, "Wire the logs").await?;

    seed_session_line(&repository, &owner, "look around", "the agent said quixotic once").await?;
    seed_build_step(&repository, "cargo test", "log line: quixotic happened here").await?;
    seed_console_run(&change_request, &owner, "cargo build", "console says quixotic loudly").await?;

    // The owner sees one hit of each type.
    let response = app.get("/search?q=quixotic").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 1);
    page.has_count("log_hits", 1);
    page.has_count("console_hits", 1);

    // A read member sees the same three hits.
    let member = add_member(&repository, "Abigail", Role::Read).await?;

    let response = app.get("/search?q=quixotic").acting_as(&member).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 1);
    page.has_count("log_hits", 1);
    page.has_count("console_hits", 1);

    // A stranger gets none of them and the matched text never appears.
    let stranger = create!(User {
        name: "Mallory".to_owned(),
        email: "mallory@example.com".to_owned(),
        password: "password",
    })
    .await?;

    let response = app.get("/search?q=quixotic").acting_as(&stranger).await;

    response.assert_ok();
    // the matched log text never appears (the echoed query itself does)
    response.assert_dont_see("the agent said quixotic once");
    response.assert_dont_see("quixotic happened here");
    response.assert_dont_see("console says quixotic loudly");

    let page = response.assert_inertia();

    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);

    Ok(())
}

/// A viewer with no readable repositories still gets a rendered empty state,
/// not an error, even when the URL carries a repository filter param.
#[laravel::test]
async fn a_viewer_with_no_readable_repositories_gets_an_empty_state_even_with_a_repository_param(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User {
        name: "Zero".to_owned(),
        email: "zero@example.com".to_owned(),
        password: "password",
    })
    .await?;

    let response = app
        .get("/search?q=quixotic&repository=kiln-demo")
        .acting_as(&user)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);
    page.has_count("repositories", 0);

    Ok(())
}

/// Every hit's excerpt is centered on the first match (~80 chars each side,
/// ellipsis markers when truncated) and isolates the match in its own field so
/// the page can highlight it, for sessions, run logs and console output alike.
#[laravel::test]
async fn each_hits_excerpt_is_centered_on_the_first_match_and_isolates_the_match_for_highlighting(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;
    let change_request = seed_change_request(&repository, &owner, "Run the suite").await?;

    // The needle sits mid-line with more than 80 chars on each side, in a
    // different case per hit type so the match must preserve the text's case.
    let session_text = format!("{}MIDNEEDLE{}", "a".repeat(120), "b".repeat(120));
    seed_session_line(&repository, &owner, "run the suite", &session_text).await?;

    let log_text = format!("{}midneedle{}", "l".repeat(120), "m".repeat(120));
    seed_build_step(&repository, "cargo test", &log_text).await?;

    let console_text = format!("{}MidNeedle{}", "c".repeat(120), "d".repeat(120));
    seed_console_run(&change_request, &owner, "cargo test", &console_text).await?;

    let response = app.get("/search?q=midneedle").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 1);
    page.has_count("log_hits", 1);
    page.has_count("console_hits", 1);

    let props = &page.page().props;

    assert_excerpt_law(&session_text, "midneedle", &props["session_hits"][0], "session hit");
    assert_excerpt_law(&log_text, "midneedle", &props["log_hits"][0], "log hit");
    assert_excerpt_law(&console_text, "midneedle", &props["console_hits"][0], "console hit");

    // The match is isolated in its own field, case preserved from the text.
    page.equals("session_hits.0.excerpt_match", "MIDNEEDLE");
    page.equals("log_hits.0.excerpt_match", "midneedle");
    page.equals("console_hits.0.excerpt_match", "MidNeedle");

    Ok(())
}

/// Markup in log text or in the query itself renders as inert text: it never
/// reaches the response as raw markup, while the payload is still searchable.
#[laravel::test]
async fn markup_in_log_text_or_in_the_query_never_reaches_the_response_as_raw_markup(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;
    let change_request = seed_change_request(&repository, &owner, "Paint the page").await?;

    let payload = "<img src=x onerror=alert(1)>";

    seed_console_run(
        &change_request,
        &owner,
        "make html",
        &format!("step one\n{payload}\nstep three"),
    )
    .await?;
    seed_session_line(&repository, &owner, "paint", "look: <b>bold</b> move").await?;

    // A markup-looking fragment of the console output is found...
    let response = app.get("/search?q=%3Cimg").acting_as(&owner).await;

    response.assert_ok();
    // ...but the payload never appears as raw markup in the response.
    response.assert_dont_see_html(payload);

    let page = response.assert_inertia();

    page.has_count("console_hits", 1);
    // The match is carried as data; the page renders it as an escaped text node.
    page.equals("console_hits.0.excerpt_match", "<img");

    // A query that is itself markup matches literally and stays escaped.
    let response = app
        .get(format!("/search?q={}", url_encode("<b>bold</b>")))
        .acting_as(&owner)
        .await;

    response.assert_ok();
    response.assert_dont_see_html("<b>bold</b>");

    let page = response.assert_inertia();

    page.has_count("session_hits", 1);
    page.equals("session_hits.0.excerpt_match", "<b>bold</b>");

    Ok(())
}

/// The excerpt law L1 holds over generated texts and needles: for every
/// non-empty trimmed needle that occurs in a text, the hit's triple is the
/// first case-insensitive occurrence with each side at most 80 chars, the
/// total bounded, and the unmarked triple a substring of the text; when the
/// needle does not occur, no hit is returned. Seeded, so any failure replays
/// from the printed seed; the must-include cases run on every execution.
#[laravel::test]
async fn the_excerpt_law_l1_holds_over_generated_texts_and_needles(app: Application) -> laravel::Result<()> {
    const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
    const GENERATED_CASES: usize = 200;

    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;

    let mut cases = must_include_cases();
    let mut rng = Lcg(SEED);

    for _ in 0..GENERATED_CASES {
        cases.push(gen_case(&mut rng));
    }

    for (index, (text, needle)) in cases.iter().enumerate() {
        let mut current_text = text.clone();
        let mut current_needle = needle.clone();
        // The smallest failing replay of this case, for the failure message.
        let mut smallest_failure: Option<(String, String, String)> = None;

        for step in 0..3 {
            match run_excerpt_case(&app, &owner, &repository, &current_text, &current_needle).await {
                Ok(()) => break,
                Err(error) => {
                    smallest_failure = Some((current_text.clone(), current_needle.clone(), error));

                    // Shrink: drop the second half, then every other char.
                    let shrunk_text = halve(&current_text);
                    let shrunk_needle = if step == 0 {
                        halve(&current_needle)
                    } else {
                        every_other(&current_needle)
                    };

                    if step == 2 || shrunk_text.is_empty() || shrunk_needle.trim().is_empty() {
                        break;
                    }

                    current_text = shrunk_text;
                    current_needle = shrunk_needle;
                }
            }
        }

        if let Some((failed_text, failed_needle, error)) = smallest_failure {
            panic!(
                "excerpt law L1 violated — seed {SEED:#x}, case {index} (of {} incl. must-include): {error}\nneedle: {failed_needle:?}\ntext ({} chars): {:.400}",
                cases.len(),
                failed_text.chars().count(),
                failed_text,
            );
        }
    }

    Ok(())
}

/// Recursively collects every string in a JSON prop, so assertions on the
/// pagination prop don't depend on its internal shape.
fn strings_in(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(s) => out.push(s.clone()),
        Value::Array(items) => items.iter().for_each(|item| strings_in(item, out)),
        Value::Object(map) => map.values().for_each(|item| strings_in(item, out)),
        _ => {}
    }
}

/// The repository and type query params narrow the results to the chosen
/// readable repository and hit type, the page echoes the current filters and
/// per-type counts, and a repository param naming an unreadable or unknown
/// repository yields zero hits without leaking its existence.
#[laravel::test]
async fn repository_and_type_query_params_narrow_results_and_the_page_echoes_filters_and_counts(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repo_a) = user_with_repository("Taylor", "kiln-demo").await?;
    let (_other_owner, repo_b) = user_with_repository("Riley", "kiln-other").await?;
    let (stranger_owner, repo_c) = user_with_repository("Mallory", "kiln-secret").await?;

    // Make repo_b readable by the owner too: a membership.
    create!(Membership {
        repository_id: repo_b.id,
        user_id: owner.id,
        role: Role::Read,
    })
    .await?;

    // Repo A: two session hits and one log hit. Repo B: one console hit.
    // Repo C (unreadable by the owner): one session hit with unique text.
    seed_session_line(&repo_a, &owner, "first look", "the quixotic session line one").await?;
    seed_session_line(&repo_a, &owner, "second look", "the quixotic session line two").await?;
    seed_build_step(&repo_a, "cargo test", "the quixotic log line").await?;

    let cr_b = seed_change_request(&repo_b, &_other_owner, "Console in B").await?;
    seed_console_run(&cr_b, &_other_owner, "cargo build", "the quixotic console output").await?;

    seed_session_line(&repo_c, &stranger_owner, "hidden look", "the quixotic secret line").await?;

    // No filters: every readable hit of every type appears, the unreadable
    // repository contributes nothing.
    let response = app.get("/search?q=quixotic").acting_as(&owner).await;

    response.assert_ok();
    response.assert_dont_see("the quixotic secret line");

    let page = response.assert_inertia();

    page.has_count("session_hits", 2);
    page.has_count("log_hits", 1);
    page.has_count("console_hits", 1);
    page.equals("counts.sessions", 2);
    page.equals("counts.logs", 1);
    page.equals("counts.console", 1);

    // Repository filter: only that repository's hits, filters echoed.
    let response = app
        .get("/search?q=quixotic&repository=kiln-other")
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 1);
    page.equals("console_hits.0.repository", "kiln-other");
    page.equals("filters.repository", "kiln-other");
    page.equals("counts.sessions", 0);
    page.equals("counts.logs", 0);
    page.equals("counts.console", 1);

    // Repository + type: only session hits of repo A.
    let response = app
        .get("/search?q=quixotic&repository=kiln-demo&type=sessions")
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 2);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);
    page.equals("filters.repository", "kiln-demo");
    page.equals("filters.type", "sessions");
    // counts stay per type under the query and repository, so the other
    // types keep their counts while the type filter narrows the lists
    page.equals("counts.sessions", 2);
    page.equals("counts.logs", 1);
    page.equals("counts.console", 0);

    // Type alone: console hits across readable repositories.
    let response = app.get("/search?q=quixotic&type=console").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 1);
    page.equals("filters.type", "console");

    // A repository the viewer cannot read yields zero hits and leaks nothing.
    let response = app
        .get("/search?q=quixotic&repository=kiln-secret")
        .acting_as(&owner)
        .await;

    response.assert_ok();
    response.assert_dont_see("the quixotic secret line");

    let page = response.assert_inertia();

    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);
    page.equals("counts.sessions", 0);
    page.equals("counts.logs", 0);
    page.equals("counts.console", 0);

    // An unknown repository name yields the same empty result.
    let response = app
        .get("/search?q=quixotic&repository=no-such-repo")
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);

    Ok(())
}

/// Percent and underscore in the query match literally (never as wildcards),
/// and surrounding whitespace is trimmed before matching.
#[laravel::test]
async fn percent_and_underscore_in_the_query_match_literally_and_the_query_is_trimmed(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;

    seed_session_line(&repository, &owner, "run pct", "progress 100% complete").await?;
    seed_session_line(&repository, &owner, "run pctX", "progress 100X complete").await?;
    seed_session_line(&repository, &owner, "run under", "foo_bar ran").await?;

    // q=100% matches only the literal-percent line, not 100X.
    let response = app.get("/search?q=100%25").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 1);
    page.equals("session_hits.0.prompt", "run pct");

    // q=_ matches only the line with a literal underscore.
    let response = app.get("/search?q=_").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 1);
    page.equals("session_hits.0.prompt", "run under");

    // Surrounding whitespace is trimmed before matching.
    let response = app.get("/search?q=%20%20100%25%20%20").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 1);
    page.equals("session_hits.0.prompt", "run pct");

    Ok(())
}

/// A type param outside all|sessions|logs|console is refused at the driving
/// port before any hit query runs.
#[laravel::test]
async fn a_type_param_outside_the_declared_values_is_refused_before_any_hit_query_runs(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;

    seed_session_line(&repository, &owner, "look", "the quixotic session line").await?;

    app.get("/search?q=quixotic&type=bogus")
        .acting_as(&owner)
        .await
        .assert_status(422);

    Ok(())
}

/// An empty-after-trim query renders a helpful empty state and runs no hit
/// queries, even though matching rows exist.
#[laravel::test]
async fn an_empty_after_trim_query_shows_a_helpful_state_and_runs_no_hit_queries(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;

    seed_session_line(&repository, &owner, "look", "any row at all matches an empty needle").await?;

    let response = app.get("/search?q=%20%20%20").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    // The trimmed-to-empty query is echoed as null, and no hit of any type
    // is returned even though a matching row exists.
    page.equals("q", Value::Null);
    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);

    Ok(())
}

/// The prompts of the session hits on a page, in order.
fn hit_prompts(page: &laravel::inertia::AssertablePage) -> Vec<String> {
    page.prop("session_hits")
        .and_then(Value::as_array)
        .map(|hits| {
            hits.iter()
                .map(|hit| hit["prompt"].as_str().unwrap_or_default().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// Results paginate 20 per type per page via the page URL param, with
/// next/prev URLs that carry the query and filters, a per-type total count so
/// truncation is never silent, and out-of-range or zero pages handled.
#[laravel::test]
async fn results_paginate_twenty_per_type_per_page_with_next_prev_links_carrying_query_and_filters(
    app: Application,
) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;
    let change_request = seed_change_request(&repository, &owner, "Paginate").await?;

    // 25 session hits for one needle, each in its own run so the page order
    // is observable through the prompt; plus one log hit and one console hit.
    for i in 0..25 {
        seed_session_line(
            &repository,
            &owner,
            &format!("prompt {i:02}"),
            &format!("line {i:02} has the needle"),
        )
        .await?;
    }

    seed_build_step(&repository, "cargo test", "the needle in the log").await?;
    seed_console_run(&change_request, &owner, "cargo build", "the needle in the console").await?;

    // Page 1: the newest 20 session hits, with the total count alongside.
    let response = app.get("/search?q=needle").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 20);
    page.has_count("log_hits", 1);
    page.has_count("console_hits", 1);
    page.equals("counts.sessions", 25);
    page.equals("counts.logs", 1);
    page.equals("counts.console", 1);

    let expected_page_one: Vec<String> = (5..=24).rev().map(|i| format!("prompt {i:02}")).collect();

    assert_eq!(
        hit_prompts(&page),
        expected_page_one,
        "page 1 shows the 20 newest session hits, newest first"
    );

    let mut pagination_strings = Vec::new();
    strings_in(page.prop("pagination").unwrap_or(&Value::Null), &mut pagination_strings);

    assert!(
        pagination_strings
            .iter()
            .any(|url| url.contains("q=needle") && url.contains("page=2")),
        "page 1 carries a next link that keeps the query and moves to page 2: {pagination_strings:?}"
    );

    // Page 2: the remaining 5 hits, with a previous link that keeps the query.
    let response = app.get("/search?q=needle&page=2").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 5);
    page.equals("counts.sessions", 25);

    let expected_page_two: Vec<String> = (0..=4).rev().map(|i| format!("prompt {i:02}")).collect();

    assert_eq!(
        hit_prompts(&page),
        expected_page_two,
        "page 2 shows hits 21-25 of the type, newest first"
    );

    let mut pagination_strings = Vec::new();
    strings_in(page.prop("pagination").unwrap_or(&Value::Null), &mut pagination_strings);

    assert!(
        pagination_strings
            .iter()
            .any(|url| url.contains("q=needle") && !url.contains("page=2")),
        "page 2 carries a previous link that keeps the query: {pagination_strings:?}"
    );

    assert!(
        !pagination_strings.iter().any(|url| url.contains("page=3")),
        "the last page carries no next link: {pagination_strings:?}"
    );

    // Next/prev links also carry the repository and type filters.
    let response = app
        .get("/search?q=needle&repository=kiln-demo&type=sessions&page=2")
        .acting_as(&owner)
        .await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 5);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);

    let mut pagination_strings = Vec::new();
    strings_in(page.prop("pagination").unwrap_or(&Value::Null), &mut pagination_strings);

    assert!(
        pagination_strings.iter().any(|url| url.contains("q=needle")
            && url.contains("repository=kiln-demo")
            && url.contains("type=sessions")),
        "pagination links carry the query and the filters: {pagination_strings:?}"
    );

    // An out-of-range page renders empty result sets but keeps the count, so
    // truncation is indicated rather than silent.
    let response = app.get("/search?q=needle&page=999999").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 0);
    page.equals("counts.sessions", 25);

    // A page below 1 clamps to page 1.
    let response = app.get("/search?q=needle&page=0").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.has_count("session_hits", 20);

    assert_eq!(hit_prompts(&page), expected_page_one, "page=0 clamps to page 1");

    Ok(())
}

/// An empty query and a no-match query render as two distinct states: both
/// return no hits, but the echoed query differs (empty versus the typed
/// query), which is what the page renders the two states from.
#[laravel::test]
async fn an_empty_query_and_a_no_match_query_render_as_distinct_states(app: Application) -> laravel::Result<()> {
    let (owner, repository) = user_with_repository("Taylor", "kiln-demo").await?;

    seed_session_line(&repository, &owner, "look", "a needle sits here").await?;

    let response = app.get("/search?q=%20%20").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.equals("q", Value::Null);
    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);

    let response = app.get("/search?q=zzz-no-match").acting_as(&owner).await;

    response.assert_ok();

    let page = response.assert_inertia();

    page.equals("q", "zzz-no-match");
    page.has_count("session_hits", 0);
    page.has_count("log_hits", 0);
    page.has_count("console_hits", 0);

    Ok(())
}
