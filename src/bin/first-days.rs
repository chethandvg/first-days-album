// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// SPDX-FileCopyrightText: 2026 Chethan Dandebala Venkatarama

//! The command. `first-days help` says what it does.

use first_days_album::{
    CARD_S, Piece, Request, SHORT_CARD_S, Scratch, Track, check_folder, compose, tracks,
};
use serde_json::Value;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const VERSION: &str = concat!("first-days ", env!("CARGO_PKG_VERSION"));

const HELP: &str = "An album about the first weeks of life, made on your own computer

  first-days list [--json]              the tracks and their versions
  first-days render TRACK --out FOLDER  every file of a track: the sound, the manifest, the score, the band, a MIDI
                                        file, the captions, and the record that holds their hashes
  first-days check FOLDER               makes the files again and compares every byte
  first-days film TRACK --out F.mp4     the whole film with its sound, scene after scene
  first-days short TRACK --out F.mp4    an upright clip with its title and its credit
  first-days --version                  the version, on which it depends whether `check` can pass

TRACK is genesis, clock or heartbeat, or its number: 1, 2 or 3. `all` renders every track.

  --version N        the version of tracks 2 and 3, from 1 [default: 1]
  --seed N           another seed for what is composed: another piece
  --data F.json      other data for the clock, such as
                     {\"human_period_h\": 5.5, \"mouse_period_h\": [2, 3], \"segments\": 38}
  --size WxH         of a film [default: 1920x1080] or a short [default: 1080x1920]
  --fps N            frames a second, 1 to 60 [default: 30]
  --from S --to S    the stretch of a short, 15 to 60 seconds; without them a moment that we chose
  --sound F.wav      for a film: the sound as `render` wrote it before with the same settings, so that it is
                     not made again
  --visuals F        the command of visuals-core, or its visuals.mjs [default: visuals]
  --ffmpeg F         the ffmpeg program [default: ffmpeg]

Films need visuals-core (npm install -g @chethandvg/visuals-core @napi-rs/canvas) and ffmpeg. Beside each film
its captions are written into a .vtt file.
Exit status: 0 done, 1 something failed or a file is not what it should be, 2 a wrong call.
";

type Res<T> = Result<T, Box<dyn Error>>;

/// What the caller can put right by another call.
#[derive(Debug)]
struct Wrong(String);

impl std::fmt::Display for Wrong {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for Wrong {}

fn wrong<T>(text: impl Into<String>) -> Res<T> {
    Err(Box::new(Wrong(text.into())))
}

/// The options of a call, each at most once.
#[derive(Default)]
struct Call {
    names: Vec<String>,
    options: Vec<(String, String)>,
}

impl Call {
    fn read(args: &[String]) -> Res<Self> {
        let mut call = Self::default();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let Some(name) = arg.strip_prefix("--") else {
                call.names.push(arg.clone());
                continue;
            };
            let value = match name {
                "json" => String::new(),
                "version" | "seed" | "data" | "size" | "fps" | "from" | "to" | "sound"
                | "visuals" | "ffmpeg" | "out" => match args.next() {
                    Some(value) if !value.starts_with("--") => value.clone(),
                    _ => return wrong(format!("--{name} needs a value")),
                },
                _ => {
                    return wrong(format!(
                        "there is no option --{name}; `first-days help` lists them"
                    ));
                }
            };
            if call.get(name).is_some() {
                return wrong(format!("--{name} is given twice"));
            }
            call.options.push((name.to_owned(), value));
        }
        Ok(call)
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|o| o.0 == name)
            .map(|o| o.1.as_str())
    }

    /// Only these options have a meaning here.
    fn only(&self, known: &[&str]) -> Res<()> {
        match self.options.iter().find(|o| !known.contains(&o.0.as_str())) {
            None => Ok(()),
            Some((name, _)) => wrong(format!(
                "--{name} has no meaning here; there are --{}",
                known.join(", --")
            )),
        }
    }

    fn number(&self, name: &str) -> Res<Option<f64>> {
        self.get(name)
            .map_or(Ok(None), |text| match text.parse::<f64>() {
                Ok(x) if x.is_finite() => Ok(Some(x)),
                _ => wrong(format!("--{name} takes a number, got {text:?}")),
            })
    }

    fn whole(&self, name: &str) -> Res<Option<u64>> {
        self.get(name)
            .map_or(Ok(None), |text| match text.parse::<u64>() {
                Ok(n) => Ok(Some(n)),
                Err(_) => wrong(format!("--{name} takes a whole number, got {text:?}")),
            })
    }

    /// The one name after the command.
    fn name(&self, what: &str) -> Res<&str> {
        match &self.names[..] {
            [one] => Ok(one),
            [] => wrong(format!("name {what}")),
            _ => wrong(format!("only {what}, got {}", self.names.join(" "))),
        }
    }

    fn out(&self) -> Res<PathBuf> {
        self.get("out").map_or_else(
            || wrong("say with --out where to write"),
            |f| Ok(PathBuf::from(f)),
        )
    }

    /// Where a film goes.
    fn film_out(&self) -> Res<PathBuf> {
        let out = self.out()?;
        if out
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mp4"))
        {
            return Ok(out);
        }
        wrong(format!(
            "a film is an MP4 file: --out has to end in .mp4, got {}",
            out.display()
        ))
    }

    /// Frames a second.
    fn fps(&self) -> Res<u64> {
        match self.whole("fps")? {
            None => Ok(30),
            Some(n) if (1..=60).contains(&n) => Ok(n),
            Some(n) => wrong(format!("--fps takes a whole number from 1 to 60, got {n}")),
        }
    }

    fn piece(&self, track: Track) -> Res<Piece> {
        let mut request = Request::new(track);
        if let Some(version) = self.whole("version")? {
            request.version = u32::try_from(version).unwrap_or(u32::MAX);
        }
        request.seed = self.whole("seed")?;
        if let Some(file) = self.get("data") {
            let text = fs::read_to_string(file)
                .map_err(|e| Wrong(format!("{file} cannot be read: {e}")))?;
            let data = first_days_album::ClockData::from_json(text.trim_start_matches('\u{feff}'));
            request.data = Some(data.map_err(|e| Wrong(e.to_string()))?);
        }
        // Whatever is wrong with a request is the caller's to put right.
        request.check().map_err(|e| Wrong(e.to_string()))?;
        Ok(compose(&request)?)
    }

    /// Width and height.
    fn size(&self, usual: (u32, u32)) -> Res<(u32, u32)> {
        let Some(text) = self.get("size") else {
            return Ok(usual);
        };
        let sides = text
            .split_once('x')
            .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
        match sides {
            Some((w, h))
                if (64..=7680).contains(&w)
                    && (64..=7680).contains(&h)
                    && w % 2 == 0
                    && h % 2 == 0 =>
            {
                Ok((w, h))
            }
            _ => wrong(format!(
                "--size takes two even numbers from 64 to 7680, such as 1920x1080, got {text:?}"
            )),
        }
    }
}

fn track(name: &str) -> Res<Track> {
    Track::from_name(name).map_err(|e| Box::new(Wrong(e.to_string())) as Box<dyn Error>)
}

/// Prints how far something is, at most once for every tenth.
fn progress(what: String) -> impl FnMut(f64) {
    let mut said = 0;
    move |share| {
        let tenth = (share * 10.0) as u32;
        if tenth > said {
            said = tenth;
            eprintln!("{what}: {} %", 10 * tenth);
        }
    }
}

fn list(call: &Call) -> Res<()> {
    call.only(&["json"])?;
    if !call.names.is_empty() {
        return wrong("list takes no name");
    }
    if call.get("json").is_some() {
        println!("{}", serde_json::to_string_pretty(tracks())?);
        return Ok(());
    }
    for t in tracks() {
        println!(
            "{}  {}  ({}), called {}\n   {}",
            t.number,
            t.title,
            t.when,
            t.name.as_str(),
            t.about
        );
        if let Some(before) = t.before {
            println!("   Before you listen: {before}");
        }
        for v in t.versions {
            println!("   version {}  {}: {}", v.number, v.name, v.about);
        }
        println!();
    }
    Ok(())
}

fn render(call: &Call) -> Res<()> {
    call.only(&["out", "version", "seed", "data"])?;
    let folder = call.out()?;
    let name = call.name("a track to render, or `all`")?;
    let pieces = if name == "all" {
        call.only(&["out"])?;
        let each = tracks().iter().flat_map(|t| {
            t.versions.iter().map(|v| Request {
                version: v.number,
                ..Request::new(t.name)
            })
        });
        each.map(|r| compose(&r)).collect::<Result<Vec<_>, _>>()?
    } else {
        vec![call.piece(track(name)?)?]
    };
    for piece in pieces {
        let record = piece.write_folder(&folder, progress(piece.slug()))?;
        println!(
            "{} ({:.1} s): {} files in {}",
            record.title,
            record.seconds,
            record.files.len() + 1,
            folder.display()
        );
    }
    Ok(())
}

/// Whether every file is as it should be.
fn check(call: &Call) -> Res<bool> {
    call.only(&[])?;
    let report = check_folder(Path::new(call.name("the folder to check")?))?;
    for line in &report.lines {
        println!("{}  {}", if line.ok { "ok   " } else { "WRONG" }, line.what);
    }
    println!("{}", if report.pass { "PASS" } else { "FAIL" });
    Ok(report.pass)
}

/// A call of visuals-core's command, by its name, its file or its script.
fn visuals(name: &str) -> Command {
    if name.ends_with(".mjs") || name.ends_with(".js") {
        let mut run = Command::new("node");
        run.arg(name);
        run
    } else if cfg!(windows) && !name.to_lowercase().ends_with(".exe") {
        // What npm installs on Windows is a script for the shell.
        let mut run = Command::new("cmd");
        run.args(["/C", name]);
        run
    } else {
        Command::new(name)
    }
}

/// Runs a program and says what it is for when it fails.
fn done(mut run: Command, what: &str) -> Res<()> {
    let status = run
        .status()
        .map_err(|e| format!("cannot run {:?}, which {what}: {e}", run.get_program()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "{:?}, which {what}, stopped with {status}",
            run.get_program()
        )
        .into())
    }
}

/// A folder beside a film for the files on the way to it, gone at the end.
fn beside(out: &Path) -> Res<Scratch> {
    let folder = out.parent().filter(|p| !p.as_os_str().is_empty());
    Ok(Scratch::new(folder.unwrap_or(Path::new(".")), ".film")?)
}

/// The programs of a film are looked for before any sound is made.
fn try_programs(call: &Call) -> Res<(String, String)> {
    let drawer = call.get("visuals").unwrap_or("visuals").to_owned();
    let ffmpeg = call.get("ffmpeg").unwrap_or("ffmpeg").to_owned();
    if !visuals(&drawer)
        .arg("scenes")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return Err(format!("cannot run {drawer:?}, which draws the pictures. Install it with `npm install -g @chethandvg/visuals-core @napi-rs/canvas`, or name its visuals.mjs with --visuals").into());
    }
    if !Command::new(&ffmpeg)
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return Err(
            format!("cannot run {ffmpeg:?}, which joins the film; name it with --ffmpeg").into(),
        );
    }
    Ok((drawer, ffmpeg))
}

fn draw(
    drawer: &str,
    ffmpeg: &str,
    piece: &Value,
    at: &Path,
    size: (u32, u32),
    fps: u64,
    more: &[&str],
) -> Res<()> {
    let json = at.with_extension("json");
    fs::write(&json, serde_json::to_vec(piece)?)?;
    let mut run = visuals(drawer);
    run.args(["render", "-"]).arg(&json).arg("--out").arg(at);
    run.args([
        "--size",
        &format!("{}x{}", size.0, size.1),
        "--fps",
        &fps.to_string(),
        "--ffmpeg",
        ffmpeg,
    ])
    .args(more);
    done(run, "draws the picture")
}

fn film(call: &Call) -> Res<()> {
    call.only(&[
        "out", "version", "seed", "data", "size", "fps", "sound", "visuals", "ffmpeg",
    ])?;
    let (out, size, fps) = (call.film_out()?, call.size((1920, 1080))?, call.fps()?);
    let piece = call.piece(track(call.name("the track to film")?)?)?;
    // Everything that can be wrong is looked at before the first picture is drawn.
    if let Some(file) = call.get("sound") {
        let same = piece.check_sound(Path::new(file));
        same.map_err(|e| Wrong(e.to_string()))?;
    }
    let (drawer, ffmpeg) = try_programs(call)?;
    let folder = beside(&out)?;
    let sound = match call.get("sound") {
        Some(file) => PathBuf::from(file),
        None => {
            let path = folder.path().join("sound.wav");
            let mut file = std::io::BufWriter::new(fs::File::create(&path)?);
            piece.render("sound.wav", &mut file, progress("the sound".to_owned()))?;
            path
        }
    };
    // Every scene begins on a frame, so that joining them moves nothing.
    let pictures = piece.pictures_on(|s| (s * fps as f64).round() / fps as f64)?;
    let movements = piece.movements();
    let mut join = Command::new(&ffmpeg);
    join.args(["-hide_banner", "-loglevel", "error", "-y"]);
    let (mut graph, mut names) = (String::new(), String::new());
    for (i, (m, picture)) in movements.iter().zip(&pictures).enumerate() {
        let lasts = picture["options"]["duration"].as_f64().unwrap_or(0.0);
        let part = folder.path().join(format!("part-{i}.mp4"));
        eprintln!("{} of {}: {} ({})", i + 1, movements.len(), m.name, m.scene);
        // Without --to a picture goes on until its last note has died away, and the next one would come too late.
        let last = format!("{lasts:.6}");
        draw(
            &drawer,
            &ffmpeg,
            picture,
            &part,
            size,
            fps,
            &["--to", &last],
        )?;
        join.arg("-i").arg(&part);
        // The first part begins with the title card; every other one comes out of the dark, and all go back into it.
        let long = lasts + if i == 0 { CARD_S } else { 0.0 };
        let rise = if i == 0 { "" } else { "fade=t=in:st=0:d=0.5," };
        graph.push_str(&format!(
            "[{i}:v]trim=duration={long:.6},{rise}fade=t=out:st={:.3}:d=0.5[v{i}];",
            long - 0.5
        ));
        names.push_str(&format!("[v{i}]"));
    }
    let many = movements.len();
    graph.push_str(&format!(
        "{names}concat=n={many}:v=1:a=0[v];[{many}:a]adelay={}:all=1[a]",
        (1000.0 * CARD_S) as u32
    ));
    join.arg("-i")
        .arg(&sound)
        .args(["-filter_complex", &graph, "-map", "[v]", "-map", "[a]"]);
    join.args([
        "-c:v",
        "libx264",
        "-preset",
        "slow",
        "-crf",
        "18",
        "-pix_fmt",
        "yuv420p",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-movflags",
        "+faststart",
    ]);
    let title = piece.title().to_owned();
    join.args([
        "-metadata",
        &format!("title={title}"),
        "-metadata",
        "artist=Chethan Dandebala Venkatarama",
        "-metadata",
        "copyright=CC BY 4.0",
    ])
    .arg(&out);
    done(join, "joins the film")?;
    let captions = piece.film_captions(0.0, piece.seconds(), CARD_S, CARD_S)?;
    fs::write(out.with_extension("vtt"), captions)?;
    println!(
        "{} ({title}, {}x{}), with its captions in a .vtt file beside it",
        out.display(),
        size.0,
        size.1
    );
    Ok(())
}

fn short(call: &Call) -> Res<()> {
    call.only(&[
        "out", "version", "seed", "data", "size", "fps", "from", "to", "visuals", "ffmpeg",
    ])?;
    let (out, size, fps) = (call.film_out()?, call.size((1080, 1920))?, call.fps()?);
    let piece = call.piece(track(call.name("the track of the clip")?)?)?;
    let chosen = piece.moment();
    let (from, to) = match (call.number("from")?, call.number("to")?) {
        (None, None) => (chosen.from_s, chosen.to_s),
        (Some(from), Some(to)) => (from, to),
        _ => return wrong("give both --from and --to, or neither"),
    };
    if !(from >= 0.0 && to <= piece.seconds() && (15.0..=60.0).contains(&(to - from))) {
        return wrong(format!(
            "a short lasts 15 to 60 seconds and lies inside the {:.0} s of the track, got {from} to {to}",
            piece.seconds()
        ));
    }
    let (drawer, ffmpeg) = try_programs(call)?;
    let folder = beside(&out)?;
    let sound = folder.path().join("sound.wav");
    fs::write(&sound, piece.render_stretch(from, to)?)?;
    // The scene of the middle: a stretch that begins a little before a movement belongs to that one.
    let picture = piece.picture(from, to, piece.scene_at(0.5 * (from + to)))?;
    let made = folder.path().join("short.mp4");
    let audio = sound.to_string_lossy().into_owned();
    // The title lies over the first seconds: a clip that begins with silence is passed by.
    let last = format!("{:.6}", to - from);
    let card = SHORT_CARD_S.to_string();
    let more = [
        "--audio", &audio, "--card", &card, "--lead", "0", "--to", &last,
    ];
    draw(&drawer, &ffmpeg, &picture, &made, size, fps, &more)?;
    fs::rename(&made, &out)?;
    let captions = piece.film_captions(from, to, SHORT_CARD_S, 0.0)?;
    fs::write(out.with_extension("vtt"), captions)?;
    println!(
        "{} ({}, {from:.1} to {to:.1} s, {}x{}), with its captions in a .vtt file beside it",
        out.display(),
        piece.title(),
        size.0,
        size.1
    );
    Ok(())
}

fn run(args: &[String]) -> Res<bool> {
    let help = || print!("{VERSION}\n{HELP}");
    let Some((command, rest)) = args.split_first() else {
        help();
        return Ok(true);
    };
    if ["help", "--help", "-h"].contains(&command.as_str())
        || rest.iter().any(|a| a == "--help" || a == "-h")
    {
        help();
        return Ok(true);
    }
    if ["--version", "-V"].contains(&command.as_str()) && rest.is_empty() {
        println!("{VERSION}");
        return Ok(true);
    }
    let call = Call::read(rest)?;
    match command.as_str() {
        "list" => list(&call)?,
        "render" => render(&call)?,
        "check" => return check(&call),
        "film" => film(&call)?,
        "short" => short(&call)?,
        other => {
            return wrong(format!(
                "there is no command {other:?}; there are list, render, check, film and short"
            ));
        }
    }
    Ok(true)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("first-days: {e}");
            ExitCode::from(if e.is::<Wrong>() { 2 } else { 1 })
        }
    }
}
