//! The `browser` tool: a headless Chromium-family browser the agent drives over
//! the DevTools protocol, so it can open a page such as a local dev server, read
//! it, act on it, see its console and take a screenshot. Design:
//! `docs/design/plugins/Browser.md`.

use futures_util::{SinkExt, StreamExt};
use lacus_agent_capabilities::{
    host::{HostFuture, ToolExecutionContext},
    images::TOOL_IMAGE_BASE64_BYTES,
    tool_registry::{ToolContribution, ToolHandler, ToolRegistry},
};
use lacus_agent_runtime::{Names, PartRegistry, PartScope};
use lacus_agent_types::{
    ContentBlock, ImageSource, ImageSourceType, JsonObject, ToolCall, ToolContent, ToolDefinition,
    ToolResult, ToolSource,
};
use rutis::Ctx;
use rutis::host::{BoxFuture, CtxHost, DynPlugin, Effect, Key, TypeKey};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    process::Stdio,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::{Child, Command},
    sync::{Mutex as AsyncMutex, mpsc, oneshot},
};
use tokio_tungstenite::tungstenite::Message;
use tokio_util::{sync::CancellationToken, task::TaskTracker};
use url::Url;

const START_TIMEOUT: Duration = Duration::from_secs(20);
const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const LOAD_TIMEOUT: Duration = Duration::from_secs(15);
const IDLE_CLOSE: Duration = Duration::from_secs(10 * 60);
const TEXT_LIMIT: usize = 20_000;
const CONSOLE_LIMIT: usize = 200;
const REPORTED_ERRORS: usize = 10;
const VIEWPORT: (u32, u32) = (1280, 800);

const DESCRIPTION: &str = "Drive a headless browser to check a web page, such as the app the user is building on a local dev server. open loads a URL and returns the page's text, its controls and new console errors; read returns the current page again; click and type act on an element named by its visible text or a CSS selector; screenshot returns an image of the visible page; console returns the console messages and page errors so far. The browser has no cookies or sign-ins and keeps its page between calls.";

fn schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["action"],
        "properties": {
            "action": {
                "type": "string",
                "enum": ["open", "read", "click", "type", "screenshot", "console"],
                "description": "What to do."
            },
            "url": { "type": "string", "description": "For open: an http or https URL." },
            "target": {
                "type": "string",
                "description": "For click and type: the element's visible text, label or placeholder."
            },
            "selector": {
                "type": "string",
                "description": "For click and type: a CSS selector, instead of target."
            },
            "text": {
                "type": "string",
                "description": "For type: the text to enter; it replaces the field's content. Without target or selector it goes to the focused element."
            },
            "submit": { "type": "boolean", "description": "For type: press Enter afterwards." }
        }
    })
}

pub struct BrowserPlugin {
    parts: Key<PartRegistry>,
}

impl BrowserPlugin {
    pub fn new(names: &Names<'_>) -> rutis::Result<Self> {
        Ok(Self {
            parts: names.key()?,
        })
    }
}

impl DynPlugin for BrowserPlugin {
    fn name(&self) -> &str {
        "browser"
    }

    fn injects(&self) -> Vec<TypeKey> {
        vec![self.parts.erase()]
    }

    fn apply<'a>(&'a self, ctx: &'a Ctx) -> BoxFuture<'a, rutis::Result<Effect>> {
        Box::pin(async move {
            let parts = ctx.require_at(&self.parts)?;
            PartRegistry::register(&parts, ctx, PartScope::Session, "Browser", |mount| {
                Ok(Some(Box::new(BrowserSessionPlugin::new(mount.names)?)))
            })?;
            Ok(Effect::Done)
        })
    }
}

pub struct BrowserSessionPlugin {
    tools: Key<ToolRegistry>,
}

impl BrowserSessionPlugin {
    pub fn new(names: &Names<'_>) -> rutis::Result<Self> {
        Ok(Self {
            tools: names.key()?,
        })
    }
}

impl DynPlugin for BrowserSessionPlugin {
    fn name(&self) -> &str {
        "Browser"
    }

    fn injects(&self) -> Vec<TypeKey> {
        vec![self.tools.erase()]
    }

    fn apply<'a>(&'a self, ctx: &'a Ctx) -> BoxFuture<'a, rutis::Result<Effect>> {
        Box::pin(async move {
            let tools = ctx.require_at(&self.tools)?;
            let browser = Arc::new(Browser {
                page: AsyncMutex::new(None),
                calls: AtomicU64::new(0),
                closing: CancellationToken::new(),
                idle: TaskTracker::new(),
            });
            let cleanup = browser.clone();
            ctx.effect(move || async move {
                cleanup.closing.cancel();
                cleanup.idle.close();
                cleanup.idle.wait().await;
                if let Some(page) = cleanup.page.lock().await.take() {
                    page.close().await;
                }
                Ok(())
            })?;
            tools.register(
                ctx,
                ToolContribution {
                    definition: ToolDefinition {
                        name: "browser".into(),
                        description: DESCRIPTION.into(),
                        input_schema: serde_json::from_value(schema()).expect("valid tool schema"),
                        source: ToolSource::Extension,
                        risk: Some("network".into()),
                        file_changes: None,
                        metadata: None,
                    },
                    handler: Arc::new(BrowserTool { browser }),
                },
            )?;
            Ok(Effect::Done)
        })
    }
}

struct BrowserTool {
    browser: Arc<Browser>,
}

impl ToolHandler for BrowserTool {
    fn execute(
        &self,
        call: ToolCall,
        _context: ToolExecutionContext,
        cancel: CancellationToken,
    ) -> HostFuture<'_, ToolResult> {
        let browser = self.browser.clone();
        Box::pin(async move { Ok(browser.run(call, cancel).await) })
    }
}

/// The Session's browser: started by the first `open`, closed with the Session
/// or after [`IDLE_CLOSE`] without a call.
struct Browser {
    page: AsyncMutex<Option<Page>>,
    calls: AtomicU64,
    closing: CancellationToken,
    idle: TaskTracker,
}

enum Request {
    Open(Url),
    Read,
    Click(Target),
    Type {
        target: Option<Target>,
        text: String,
        submit: bool,
    },
    Screenshot,
    Console,
}

enum Target {
    Label(String),
    Selector(String),
}

fn text_field<'a>(input: &'a JsonObject, key: &str) -> Option<&'a str> {
    input
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
}

impl Request {
    fn parse(input: &JsonObject) -> Result<Self, String> {
        let target = match (text_field(input, "selector"), text_field(input, "target")) {
            (Some(selector), _) => Some(Target::Selector(selector.to_owned())),
            (None, Some(label)) => Some(Target::Label(label.to_owned())),
            (None, None) => None,
        };
        match text_field(input, "action") {
            Some("open") => {
                let raw = text_field(input, "url").ok_or("open requires a url.")?;
                let raw = if raw.contains("://") {
                    raw.to_owned()
                } else {
                    format!("http://{raw}")
                };
                let url =
                    Url::parse(&raw).map_err(|error| format!("{raw} is not a URL: {error}"))?;
                if !matches!(url.scheme(), "http" | "https") {
                    return Err("open takes an http or https URL.".into());
                }
                Ok(Self::Open(url))
            }
            Some("read") => Ok(Self::Read),
            Some("click") => target
                .map(Self::Click)
                .ok_or_else(|| "click requires target or selector.".into()),
            Some("type") => Ok(Self::Type {
                target,
                text: input
                    .get("text")
                    .and_then(Value::as_str)
                    .ok_or("type requires text.")?
                    .to_owned(),
                submit: input.get("submit").and_then(Value::as_bool) == Some(true),
            }),
            Some("screenshot") => Ok(Self::Screenshot),
            Some("console") => Ok(Self::Console),
            _ => Err("action must be open, read, click, type, screenshot or console.".into()),
        }
    }
}

impl Browser {
    async fn run(self: &Arc<Self>, call: ToolCall, cancel: CancellationToken) -> ToolResult {
        let request = match Request::parse(&call.input) {
            Ok(request) => request,
            Err(message) => return ToolResult::error(message),
        };
        let mut page = self.page.lock().await;
        let outcome = tokio::select! {
            _ = cancel.cancelled() => Err("Call cancelled.".to_owned()),
            _ = self.closing.cancelled() => Err("Call cancelled.".to_owned()),
            outcome = act(&mut page, request) => outcome,
        };
        drop(page);
        let call = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        self.close_when_idle(call);
        outcome.unwrap_or_else(ToolResult::error)
    }

    fn close_when_idle(self: &Arc<Self>, call: u64) {
        let browser = self.clone();
        self.idle.spawn(async move {
            tokio::select! {
                _ = tokio::time::sleep(IDLE_CLOSE) => {}
                _ = browser.closing.cancelled() => return,
            }
            if browser.calls.load(Ordering::SeqCst) != call {
                return;
            }
            if let Some(page) = browser.page.lock().await.take() {
                page.close().await;
            }
        });
    }
}

async fn act(slot: &mut Option<Page>, request: Request) -> Result<ToolResult, String> {
    if slot
        .as_ref()
        .is_some_and(|page| page.cdp.closed.is_cancelled())
        && let Some(page) = slot.take()
    {
        page.close().await;
    }
    if slot.is_none() {
        if !matches!(request, Request::Open(_)) {
            return Err("No page is open. Use action open with a URL first.".into());
        }
        *slot = Some(Page::launch().await?);
    }
    let page = slot.as_mut().expect("a page was opened above");
    match request {
        Request::Open(url) => {
            page.navigate(&url).await?;
            page.snapshot("Opened").await
        }
        Request::Read => page.snapshot("Page").await,
        Request::Click(target) => {
            let clicked = page.find(&target, "click").await?;
            page.settle().await;
            page.snapshot(&format!("Clicked {clicked} on")).await
        }
        Request::Type {
            target,
            text,
            submit,
        } => {
            let field = match &target {
                Some(target) => page.find(target, "focus").await?,
                None => page.focused().await?,
            };
            page.call("Input.insertText", json!({ "text": text }))
                .await?;
            if submit {
                page.press_enter().await?;
                page.settle().await;
            }
            page.snapshot(&format!("Typed into {field} on")).await
        }
        Request::Screenshot => page.screenshot().await,
        Request::Console => Ok(ToolResult::text(page.console.lock().unwrap().report())),
    }
}

struct Page {
    child: Child,
    profile: PathBuf,
    cdp: Cdp,
    session: String,
    console: Arc<Mutex<Console>>,
}

impl Page {
    async fn launch() -> Result<Self, String> {
        let binary = browser_binary().ok_or(
            "No Chrome, Chromium, Edge or Brave was found. Install one, or set LACUS_BROWSER to its executable.",
        )?;
        let profile = std::env::temp_dir().join(format!("lacus-browser-{}", uuid::Uuid::new_v4()));
        let mut child = Command::new(&binary)
            .arg("--headless=new")
            .arg("--remote-debugging-port=0")
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg(format!("--window-size={},{}", VIEWPORT.0, VIEWPORT.1))
            .args([
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-extensions",
                "--disable-background-networking",
                "--disable-sync",
                "--mute-audio",
                "--hide-scrollbars",
                "about:blank",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| format!("{} could not start: {error}", binary.display()))?;
        let stderr = child.stderr.take().expect("stderr is piped");
        let (found, endpoint) = oneshot::channel();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            let mut found = Some(found);
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(url) = line.strip_prefix("DevTools listening on ")
                    && let Some(found) = found.take()
                {
                    let _ = found.send(url.trim().to_owned());
                }
            }
        });
        let launched = async {
            let endpoint = tokio::time::timeout(START_TIMEOUT, endpoint)
                .await
                .ok()
                .and_then(Result::ok)
                .ok_or("The browser did not open its DevTools endpoint in time.")?;
            let (socket, _) = tokio_tungstenite::connect_async(endpoint.as_str())
                .await
                .map_err(|error| format!("The browser's DevTools endpoint refused: {error}"))?;
            let console = Arc::new(Mutex::new(Console::default()));
            let cdp = Cdp::start(socket, console.clone());
            let target = cdp
                .call(None, "Target.createTarget", json!({ "url": "about:blank" }))
                .await?;
            let target = target["targetId"]
                .as_str()
                .ok_or("The browser opened no page.")?;
            let attached = cdp
                .call(
                    None,
                    "Target.attachToTarget",
                    json!({ "targetId": target, "flatten": true }),
                )
                .await?;
            let session = attached["sessionId"]
                .as_str()
                .ok_or("The browser did not attach to its page.")?
                .to_owned();
            for method in ["Page.enable", "Runtime.enable", "Log.enable"] {
                cdp.call(Some(&session), method, json!({})).await?;
            }
            Ok::<_, String>((cdp, session, console))
        };
        match launched.await {
            Ok((cdp, session, console)) => Ok(Self {
                child,
                profile,
                cdp,
                session,
                console,
            }),
            Err(error) => {
                let _ = child.kill().await;
                remove_profile(profile).await;
                Err(error)
            }
        }
    }

    async fn close(mut self) {
        self.cdp.closed.cancel();
        let _ = self.child.kill().await;
        remove_profile(self.profile).await;
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        self.cdp.call(Some(&self.session), method, params).await
    }

    async fn evaluate(&self, expression: &str) -> Result<Value, String> {
        let result = self
            .call(
                "Runtime.evaluate",
                json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }),
            )
            .await?;
        if let Some(details) = result.get("exceptionDetails") {
            let message = details["exception"]["description"]
                .as_str()
                .or(details["text"].as_str())
                .unwrap_or("The page threw an exception.");
            return Err(message.to_owned());
        }
        Ok(result["result"]["value"].clone())
    }

    async fn navigate(&self, url: &Url) -> Result<(), String> {
        let result = self
            .call("Page.navigate", json!({ "url": url.as_str() }))
            .await?;
        if let Some(error) = result["errorText"]
            .as_str()
            .filter(|error| !error.is_empty())
        {
            return Err(format!("{url} could not be opened: {error}"));
        }
        self.settle().await;
        Ok(())
    }

    /// Waits for the document to finish loading, then briefly for scripts to render.
    async fn settle(&self) {
        let deadline = tokio::time::Instant::now() + LOAD_TIMEOUT;
        loop {
            tokio::time::sleep(Duration::from_millis(150)).await;
            let state = self.evaluate("document.readyState").await;
            if state.ok().as_ref().and_then(Value::as_str) == Some("complete")
                || tokio::time::Instant::now() >= deadline
            {
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(400)).await;
    }

    async fn find(&self, target: &Target, action: &str) -> Result<String, String> {
        let (selector, label) = match target {
            Target::Selector(selector) => (Value::String(selector.clone()), Value::Null),
            Target::Label(label) => (Value::Null, Value::String(label.clone())),
        };
        let found = self
            .evaluate(&format!(
                "({FIND_SCRIPT})({selector}, {label}, {})",
                json!(action)
            ))
            .await?;
        found
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| match target {
                Target::Selector(selector) => {
                    format!("No element matches the selector {selector}.")
                }
                Target::Label(label) => format!("No visible element is named \"{label}\"."),
            })
    }

    async fn focused(&self) -> Result<String, String> {
        self.evaluate(FOCUSED_SCRIPT)
            .await?
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "Nothing is focused; name the field with target or selector.".into())
    }

    async fn press_enter(&self) -> Result<(), String> {
        for kind in ["keyDown", "keyUp"] {
            self.call(
                "Input.dispatchKeyEvent",
                json!({
                    "type": kind,
                    "key": "Enter",
                    "code": "Enter",
                    "windowsVirtualKeyCode": 13,
                    "nativeVirtualKeyCode": 13,
                    "text": if kind == "keyDown" { "\r" } else { "" },
                }),
            )
            .await?;
        }
        Ok(())
    }

    async fn snapshot(&self, heading: &str) -> Result<ToolResult, String> {
        let page = self.evaluate(SNAPSHOT_SCRIPT).await?;
        let mut text = format!(
            "{heading} {}\nTitle: {}\n\n",
            page["url"].as_str().unwrap_or(""),
            page["title"].as_str().unwrap_or("")
        );
        let body = page["text"].as_str().unwrap_or("").trim();
        let shown: String = body.chars().take(TEXT_LIMIT).collect();
        text.push_str(if shown.is_empty() {
            "(The page shows no text.)"
        } else {
            &shown
        });
        if shown.len() < body.len() {
            text.push_str(&format!("\n[Page text cut at {TEXT_LIMIT} characters.]"));
        }
        if let Some(controls) = page["controls"]
            .as_array()
            .filter(|controls| !controls.is_empty())
        {
            text.push_str(&format!("\n\nControls ({}):", controls.len()));
            for control in controls.iter().filter_map(Value::as_str) {
                text.push_str(&format!("\n- {control}"));
            }
        }
        let errors = self.console.lock().unwrap().take_errors();
        if !errors.is_empty() {
            text.push_str(&format!("\n\nNew console errors ({}):", errors.len()));
            for error in errors.iter().take(REPORTED_ERRORS) {
                text.push_str(&format!("\n- {error}"));
            }
            if errors.len() > REPORTED_ERRORS {
                text.push_str("\n- … use action console for the rest.");
            }
        }
        Ok(ToolResult::text(text))
    }

    async fn screenshot(&self) -> Result<ToolResult, String> {
        let url = self.evaluate("location.href").await?;
        let mut data = String::new();
        for quality in [75, 40] {
            let shot = self
                .call(
                    "Page.captureScreenshot",
                    json!({ "format": "jpeg", "quality": quality }),
                )
                .await?;
            data = shot["data"].as_str().unwrap_or("").to_owned();
            if (data.len() as u64) <= TOOL_IMAGE_BASE64_BYTES {
                break;
            }
        }
        if data.is_empty() || data.len() as u64 > TOOL_IMAGE_BASE64_BYTES {
            return Err("The screenshot is too large to return.".into());
        }
        Ok(ToolResult {
            content: ToolContent::Blocks(vec![
                ContentBlock::Text {
                    text: format!(
                        "Screenshot of {} at {}x{}.",
                        url.as_str().unwrap_or(""),
                        VIEWPORT.0,
                        VIEWPORT.1
                    ),
                },
                ContentBlock::Image {
                    source: ImageSource {
                        source_type: ImageSourceType::Base64,
                        media_type: "image/jpeg".into(),
                        data: Some(data),
                        url: None,
                    },
                },
            ]),
            ..ToolResult::text(String::new())
        })
    }
}

async fn remove_profile(profile: PathBuf) {
    let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(profile)).await;
}

/// The browser `LACUS_BROWSER` names, else the first installed Chrome,
/// Chromium, Edge or Brave.
fn browser_binary() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("LACUS_BROWSER") {
        let path = PathBuf::from(path);
        return path.is_file().then_some(path);
    }
    let mut candidates = Vec::new();
    if cfg!(target_os = "macos") {
        let apps = [
            "Google Chrome.app/Contents/MacOS/Google Chrome",
            "Chromium.app/Contents/MacOS/Chromium",
            "Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
            "Brave Browser.app/Contents/MacOS/Brave Browser",
        ];
        let mut roots = vec![PathBuf::from("/Applications")];
        if let Some(home) = std::env::var_os("HOME") {
            roots.push(PathBuf::from(home).join("Applications"));
        }
        for root in &roots {
            candidates.extend(apps.iter().map(|app| root.join(app)));
        }
    }
    if cfg!(windows) {
        for variable in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(root) = std::env::var_os(variable).map(PathBuf::from) {
                candidates.push(root.join(r"Google\Chrome\Application\chrome.exe"));
                candidates.push(root.join(r"Microsoft\Edge\Application\msedge.exe"));
                candidates.push(root.join(r"BraveSoftware\Brave-Browser\Application\brave.exe"));
            }
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for name in [
            "google-chrome",
            "google-chrome-stable",
            "chromium",
            "chromium-browser",
            "microsoft-edge",
            "brave-browser",
        ] {
            candidates.extend(std::env::split_paths(&paths).map(|dir| dir.join(name)));
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

type Pending = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>>;

/// One DevTools connection: requests by id, events into the console.
struct Cdp {
    outgoing: mpsc::UnboundedSender<Message>,
    pending: Pending,
    next: AtomicU64,
    closed: CancellationToken,
}

impl Cdp {
    fn start<S>(socket: S, console: Arc<Mutex<Console>>) -> Self
    where
        S: futures_util::Sink<Message>
            + futures_util::Stream<Item = Result<Message, tokio_tungstenite::tungstenite::Error>>
            + Send
            + 'static,
    {
        let (mut sink, mut stream) = socket.split();
        let (outgoing, mut queue) = mpsc::unbounded_channel::<Message>();
        let pending = Pending::default();
        let closed = CancellationToken::new();
        let writer_closed = closed.clone();
        tokio::spawn(async move {
            loop {
                let message = tokio::select! {
                    message = queue.recv() => message,
                    _ = writer_closed.cancelled() => None,
                };
                let Some(message) = message else { break };
                if sink.send(message).await.is_err() {
                    break;
                }
            }
            writer_closed.cancel();
        });
        let (reader_pending, reader_closed) = (pending.clone(), closed.clone());
        tokio::spawn(async move {
            loop {
                let message = tokio::select! {
                    message = stream.next() => message,
                    _ = reader_closed.cancelled() => None,
                };
                let Some(Ok(message)) = message else { break };
                let Message::Text(text) = message else {
                    continue;
                };
                let Ok(value) = serde_json::from_str::<Value>(text.as_str()) else {
                    continue;
                };
                if let Some(id) = value["id"].as_u64() {
                    if let Some(sender) = reader_pending.lock().unwrap().remove(&id) {
                        let _ = sender.send(match value.get("error") {
                            Some(error) => Err(error["message"]
                                .as_str()
                                .unwrap_or("The browser refused the request.")
                                .to_owned()),
                            None => Ok(value["result"].clone()),
                        });
                    }
                } else if let Some(method) = value["method"].as_str() {
                    console.lock().unwrap().observe(method, &value["params"]);
                }
            }
            reader_closed.cancel();
            reader_pending.lock().unwrap().clear();
        });
        Self {
            outgoing,
            pending,
            next: AtomicU64::new(1),
            closed,
        }
    }

    async fn call(
        &self,
        session: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, sender);
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            message["sessionId"] = json!(session);
        }
        if self
            .outgoing
            .send(Message::Text(message.to_string().into()))
            .is_err()
        {
            self.pending.lock().unwrap().remove(&id);
            return Err("The browser connection closed.".into());
        }
        match tokio::time::timeout(COMMAND_TIMEOUT, receiver).await {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(_)) => Err("The browser connection closed.".into()),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                Err(format!("The browser did not answer {method} in time."))
            }
        }
    }
}

/// The page's console messages and errors, newest last, and the errors not yet
/// reported with a page.
#[derive(Default)]
struct Console {
    entries: VecDeque<String>,
    errors: Vec<String>,
}

impl Console {
    fn observe(&mut self, method: &str, params: &Value) {
        let (level, text) = match method {
            "Runtime.consoleAPICalled" => (
                params["type"].as_str().unwrap_or("log").to_owned(),
                params["args"]
                    .as_array()
                    .map(|args| args.iter().map(remote_text).collect::<Vec<_>>().join(" "))
                    .unwrap_or_default(),
            ),
            "Runtime.exceptionThrown" => {
                let details = &params["exceptionDetails"];
                (
                    "error".to_owned(),
                    details["exception"]["description"]
                        .as_str()
                        .or(details["text"].as_str())
                        .unwrap_or("Uncaught exception")
                        .to_owned(),
                )
            }
            "Log.entryAdded" => {
                let entry = &params["entry"];
                let source = entry["url"]
                    .as_str()
                    .filter(|url| !url.is_empty())
                    .map(|url| format!(" ({url})"))
                    .unwrap_or_default();
                (
                    entry["level"].as_str().unwrap_or("info").to_owned(),
                    format!("{}{source}", entry["text"].as_str().unwrap_or("")),
                )
            }
            _ => return,
        };
        let line = format!(
            "{level}: {}",
            text.lines().take(6).collect::<Vec<_>>().join("\n  ")
        );
        if level == "error" {
            self.errors.push(line.clone());
        }
        self.entries.push_back(line);
        if self.entries.len() > CONSOLE_LIMIT {
            self.entries.pop_front();
        }
    }

    fn take_errors(&mut self) -> Vec<String> {
        std::mem::take(&mut self.errors)
    }

    fn report(&mut self) -> String {
        self.errors.clear();
        if self.entries.is_empty() {
            return "The console is empty.".into();
        }
        let mut text = format!("Console ({} messages, oldest first):", self.entries.len());
        for entry in &self.entries {
            text.push_str(&format!("\n- {entry}"));
        }
        text
    }
}

fn remote_text(value: &Value) -> String {
    match &value["value"] {
        Value::String(text) => text.clone(),
        Value::Null => value["description"]
            .as_str()
            .or(value["unserializableValue"].as_str())
            .unwrap_or("")
            .to_owned(),
        other => other.to_string(),
    }
}

const SNAPSHOT_SCRIPT: &str = r#"(() => {
  const clean = (value) => (value || "").replace(/\s+/g, " ").trim();
  const controls = [];
  for (const el of document.querySelectorAll('a[href], button, input, textarea, select, summary, [role="button"], [role="link"], [role="tab"], [role="menuitem"], [role="checkbox"], [role="switch"], [contenteditable="true"]')) {
    const box = el.getBoundingClientRect();
    if (box.width === 0 && box.height === 0) continue;
    const kind = el.tagName.toLowerCase() + (el.tagName === "INPUT" ? `[${el.type}]` : "");
    const label = clean(el.getAttribute("aria-label") || el.innerText || el.value || el.placeholder || el.title || el.name).slice(0, 80);
    controls.push(label ? `${kind} "${label}"` : kind);
    if (controls.length >= 60) break;
  }
  return { url: location.href, title: document.title, text: document.body ? document.body.innerText : "", controls };
})()"#;

const FIND_SCRIPT: &str = r#"(selector, label, action) => {
  const clean = (value) => (value || "").replace(/\s+/g, " ").trim();
  const names = (node) => [node.getAttribute("aria-label"), node.innerText, node.value, node.placeholder, node.title, node.name].map((name) => clean(name).toLowerCase());
  const visible = (node) => { const box = node.getBoundingClientRect(); return box.width > 0 || box.height > 0; };
  let el = null;
  if (selector) {
    el = document.querySelector(selector);
  } else {
    const want = clean(label).toLowerCase();
    const candidates = [...document.querySelectorAll('a, button, input, textarea, select, label, summary, option, [role], [contenteditable="true"], [tabindex]')].filter(visible);
    el = candidates.find((node) => names(node).includes(want))
      || candidates.filter((node) => names(node).some((name) => name.includes(want))).sort((a, b) => clean(a.innerText).length - clean(b.innerText).length)[0]
      || null;
    if (el && el.tagName === "LABEL" && el.control) el = el.control;
  }
  if (!el) return null;
  el.scrollIntoView({ block: "center", inline: "center" });
  const name = clean(el.getAttribute("aria-label") || el.innerText || el.value || el.placeholder || el.title || el.name).slice(0, 80);
  const description = el.tagName.toLowerCase() + (name ? ` "${name}"` : "");
  if (action === "click") {
    el.click();
  } else {
    el.focus();
    if (typeof el.select === "function") el.select();
    else if (el.isContentEditable) {
      const range = document.createRange();
      range.selectNodeContents(el);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
    }
  }
  return description;
}"#;

const FOCUSED_SCRIPT: &str = r#"(() => {
  const el = document.activeElement;
  if (!el || el === document.body) return null;
  const name = (el.getAttribute("aria-label") || el.placeholder || el.name || "").replace(/\s+/g, " ").trim().slice(0, 80);
  return el.tagName.toLowerCase() + (name ? ` "${name}"` : "");
})()"#;
