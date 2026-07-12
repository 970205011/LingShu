//! Shared SurrealDB backend — holds the Tokio runtime and WebSocket connection.
//!
//! `SessionDb` and `KanbanDb` both hold an `Arc<SurrealBackend>` instead of
//! managing their own runtime. This avoids redundant runtime creation and
//! keeps a single WebSocket connection per database.
//!
//! ## Data isolation
//!
//! For tests, use [`SurrealBackend::open`] with a unique `database` name
//! (e.g. `test_state_<uuid>`) so each test gets its own isolated database.

use std::process::{Command, Stdio};
use std::sync::Arc;
use std::path::PathBuf;

use surrealdb::engine::remote::ws::{Client, Ws};
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;

use edgecrab_types::AgentError;

const DEFAULT_URL: &str = "ws://localhost:8000";
const DEFAULT_NAMESPACE: &str = "ec";
const DEFAULT_DATABASE: &str = "sessions";
const DEFAULT_USERNAME: &str = "root";
const DEFAULT_PASSWORD: &str = "root";

fn env_or_default(env_var: &str, default: &str) -> String {
    std::env::var(env_var).unwrap_or_else(|_| default.to_string())
}

fn surreal_command_available() -> bool {
    Command::new("surreal")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn find_surreal_binary() -> Option<PathBuf> {
    if surreal_command_available() {
        return Some(PathBuf::from("surreal"));
    }
    
    let possible_paths = [
        dirs::home_dir().map(|h| h.join(".surrealdb").join("surreal")),
        dirs::home_dir().map(|h| h.join(".cargo").join("bin").join("surreal")),
        Some(PathBuf::from("/usr/local/bin/surreal")),
        Some(PathBuf::from("/usr/bin/surreal")),
    ];
    
    for path in possible_paths.into_iter().flatten() {
        if path.exists() {
            return Some(path);
        }
    }
    
    None
}

fn install_surreal() -> Result<(), AgentError> {
    let status = Command::new("bash")
        .args(["-c", "curl -sSf https://install.surrealdb.com | sh"])
        .status()
        .map_err(|e| AgentError::Database(format!("Failed to run SurrealDB install script: {}", e)))?;
    
    if !status.success() {
        return Err(AgentError::Database(
            "Failed to install SurrealDB. Please install it manually: https://surrealdb.com/install".to_string()
        ));
    }
    
    Ok(())
}

fn surreal_data_dir() -> Result<PathBuf, AgentError> {
    let home = edgecrab_home();
    let data_dir = home.join("surreal_data");
    std::fs::create_dir_all(&data_dir)
        .map_err(|e| AgentError::Database(format!("Failed to create SurrealDB data directory: {}", e)))?;
    Ok(data_dir)
}

pub fn edgecrab_home() -> PathBuf {
    std::env::var("LINGSHU_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            dirs::home_dir()
                .expect("no home directory found")
                .join(".edgecrab")
        })
}

fn start_surreal_server() -> Result<(), AgentError> {
    let data_dir = surreal_data_dir()?;
    
    let surreal_path = find_surreal_binary()
        .ok_or_else(|| AgentError::Database("SurrealDB binary not found. Please install it: https://surrealdb.com/install".to_string()))?;
    
    let url = env_or_default("SURREAL_URL", DEFAULT_URL);
    let bind_addr = url
        .strip_prefix("ws://")
        .or_else(|| url.strip_prefix("wss://"))
        .unwrap_or(&url)
        .replace("localhost", "127.0.0.1");
    
    let mut child = Command::new(surreal_path)
        .args([
            "start",
            "-u", env_or_default("SURREAL_USERNAME", DEFAULT_USERNAME).as_str(),
            "-p", env_or_default("SURREAL_PASSWORD", DEFAULT_PASSWORD).as_str(),
            "-b", &bind_addr,
            &format!("rocksdb://{}", data_dir.display()),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| AgentError::Database(format!("Failed to start SurrealDB server: {}", e)))?;
    
    // Quick check: if the process exits immediately, it failed to start
    std::thread::sleep(std::time::Duration::from_millis(500));
    if let Ok(Some(exit_status)) = child.try_wait() {
        if !exit_status.success() {
            return Err(AgentError::Database("SurrealDB server failed to start. Check if another instance is already running.".to_string()));
        }
    }
    
    Ok(())
}

pub fn ensure_surreal_available() -> Result<(), AgentError> {
    // First check if surreal is already available (PATH or known locations)
    if find_surreal_binary().is_some() {
        return Ok(());
    }
    
    tracing::info!("SurrealDB not found, installing...");
    install_surreal()?;
    
    // After installation, check again (the installer puts it in ~/.surrealdb/)
    if find_surreal_binary().is_some() {
        return Ok(());
    }
    
    Err(AgentError::Database(
        "SurrealDB installation succeeded but binary not found. \
         Please add ~/.surrealdb to your PATH: export PATH=$HOME/.surrealdb:$PATH".to_string()
    ))
}

pub fn ensure_surreal_running() -> Result<(), AgentError> {
    ensure_surreal_available()?;
    
    // Quick connectivity check — try to connect
    if let Ok(backend) = SurrealBackend::open_default() {
        let _ = backend.db();
        return Ok(());
    }
    
    tracing::info!("SurrealDB not responding, starting server...");
    start_surreal_server()?;
    
    // Wait and verify connection with progressive backoff
    for attempt in 1..=5 {
        std::thread::sleep(std::time::Duration::from_millis(500 * attempt));
        if let Ok(backend) = SurrealBackend::open_default() {
            let _ = backend.db();
            tracing::info!("SurrealDB started successfully");
            return Ok(());
        }
    }
    
    Err(AgentError::Database(
        "SurrealDB server was started but connection failed after 7.5s. \
         Check if another instance is already running or if the port is in use.".to_string()
    ))
}

pub fn surreal_status() -> Result<String, AgentError> {
    let url = env_or_default("SURREAL_URL", DEFAULT_URL);
    
    match SurrealBackend::open_default() {
        Ok(backend) => {
            let _ = backend.db();
            Ok(format!("SurrealDB is running at {}", url))
        }
        Err(e) => Ok(format!("SurrealDB is not running: {}", e)),
    }
}

pub fn surreal_stop() -> Result<(), AgentError> {
    let result = Command::new("pkill")
        .args(["-f", "surreal start"])
        .status();
    
    match result {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err(AgentError::Database("No SurrealDB process found".to_string())),
        Err(e) => Err(AgentError::Database(format!("Failed to stop SurrealDB: {}", e))),
    }
}

struct AsyncSafeRuntime {
    rt: Option<tokio::runtime::Runtime>,
}

impl AsyncSafeRuntime {
    fn new(rt: tokio::runtime::Runtime) -> Self {
        Self { rt: Some(rt) }
    }
}

impl Drop for AsyncSafeRuntime {
    fn drop(&mut self) {
        if tokio::runtime::Handle::try_current().is_ok() {
            if let Some(rt) = self.rt.take() {
                std::thread::spawn(move || drop(rt));
            }
        }
    }
}

/// Shared SurrealDB backend — owns the runtime and WebSocket connection.
///
/// Cloning is cheap (inner `Arc`). Multiple `SessionDb` / `KanbanDb` instances
/// can share the same backend when they need to access the same database.
pub struct SurrealBackend {
    db: Arc<Surreal<Client>>,
    rt: Arc<AsyncSafeRuntime>,
}

impl SurrealBackend {
    /// Execute an async future on the internal runtime.
    ///
    /// When called from within an existing Tokio runtime (e.g. `#[tokio::test]`),
    /// spawns a dedicated thread to avoid "Cannot start a runtime from within
    /// a runtime" panics. The WebSocket connection lives on `self.rt`, so all
    /// queries must go through this method rather than `self.rt.block_on`
    /// directly.
    pub fn block_on_async<F: std::future::Future + Send>(&self, fut: F) -> F::Output
    where
        F::Output: Send,
    {
        if tokio::runtime::Handle::try_current().is_ok() {
            let rt = Arc::clone(&self.rt);
            std::thread::scope(|s| {
                s.spawn(move || rt.rt.as_ref().unwrap().block_on(fut))
                    .join()
                    .expect("db thread panicked")
            })
        } else {
            self.rt.rt.as_ref().unwrap().block_on(fut)
        }
    }

    /// Borrow the underlying SurrealDB client.
    pub fn db(&self) -> &Surreal<Client> {
        &self.db
    }

    /// Connect to a SurrealDB server via WebSocket.
    pub async fn connect(
        url: &str,
        namespace: &str,
        database: &str,
        username: &str,
        password: &str,
    ) -> Result<Arc<Self>, AgentError> {
        let db = Self::connect_db(url, namespace, database, username, password).await?;
        let rt = Arc::new(AsyncSafeRuntime::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .worker_threads(2)
                .build()
                .map_err(|e| AgentError::Database(format!("Failed to create runtime: {}", e)))?,
        ));
        Ok(Arc::new(Self {
            db: Arc::new(db),
            rt,
        }))
    }

    async fn connect_db(
        url: &str,
        namespace: &str,
        database: &str,
        username: &str,
        password: &str,
    ) -> Result<Surreal<Client>, AgentError> {
        let address = url
            .strip_prefix("ws://")
            .or_else(|| url.strip_prefix("wss://"))
            .unwrap_or(url);

        let db = Surreal::new::<Ws>(address)
            .await
            .map_err(|e| AgentError::Database(format!("Failed to connect to SurrealDB: {}", e)))?;

        db.signin(Root {
            username: username.to_string(),
            password: password.to_string(),
        })
        .await
        .map_err(|e| AgentError::Database(format!("Authentication failed: {}", e)))?;

        db.query(format!("DEFINE NAMESPACE IF NOT EXISTS {};", namespace))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to create namespace: {}", e)))?;

        db.query(format!("DEFINE DATABASE IF NOT EXISTS {};", database))
            .await
            .map_err(|e| AgentError::Database(format!("Failed to create database: {}", e)))?;

        db.use_ns(namespace).use_db(database).await.map_err(|e| {
            AgentError::Database(format!("Failed to select namespace/database: {}", e))
        })?;

        Ok(db)
    }

    /// Connect to local SurrealDB with default settings (database = "sessions").
    ///
    /// Environment variables override defaults:
    /// - SURREAL_URL: WebSocket URL (default: ws://localhost:8000)
    /// - SURREAL_NAMESPACE: Namespace (default: ec)
    /// - SURREAL_DATABASE: Database name (default: sessions)
    /// - SURREAL_USERNAME: Username (default: root)
    /// - SURREAL_PASSWORD: Password (default: root)
    pub async fn connect_local() -> Result<Arc<Self>, AgentError> {
        Self::connect(
            &env_or_default("SURREAL_URL", DEFAULT_URL),
            &env_or_default("SURREAL_NAMESPACE", DEFAULT_NAMESPACE),
            &env_or_default("SURREAL_DATABASE", DEFAULT_DATABASE),
            &env_or_default("SURREAL_USERNAME", DEFAULT_USERNAME),
            &env_or_default("SURREAL_PASSWORD", DEFAULT_PASSWORD),
        )
        .await
    }

    /// Synchronous open with a specific database name.
    ///
    /// Use this for tests to get data isolation — each test should use a
    /// unique `database` name (e.g. `test_state_<uuid>`).
    ///
    /// Environment variables override defaults:
    /// - SURREAL_URL: WebSocket URL (default: ws://localhost:8000)
    /// - SURREAL_NAMESPACE: Namespace (default: ec)
    /// - SURREAL_USERNAME: Username (default: root)
    /// - SURREAL_PASSWORD: Password (default: root)
    pub fn open(database: &str) -> Result<Arc<Self>, AgentError> {
        let rt = Arc::new(AsyncSafeRuntime::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .worker_threads(2)
                .build()
                .map_err(|e| AgentError::Database(format!("Failed to create runtime: {}", e)))?,
        ));

        let url = env_or_default("SURREAL_URL", DEFAULT_URL);
        let namespace = env_or_default("SURREAL_NAMESPACE", DEFAULT_NAMESPACE);
        let username = env_or_default("SURREAL_USERNAME", DEFAULT_USERNAME);
        let password = env_or_default("SURREAL_PASSWORD", DEFAULT_PASSWORD);

        let db = if tokio::runtime::Handle::try_current().is_ok() {
            let rt_clone = Arc::clone(&rt);
            let db_name = database.to_string();
            let url_clone = url.clone();
            let namespace_clone = namespace.clone();
            let username_clone = username.clone();
            let password_clone = password.clone();
            std::thread::scope(|s| {
                s.spawn(move || rt_clone.rt.as_ref().unwrap().block_on(Self::connect_db(
                    &url_clone,
                    &namespace_clone,
                    &db_name,
                    &username_clone,
                    &password_clone,
                )))
                    .join()
                    .expect("db connection thread panicked")
            })
        } else {
            rt.rt.as_ref().unwrap().block_on(Self::connect_db(
                &url,
                &namespace,
                database,
                &username,
                &password,
            ))
        }?;

        Ok(Arc::new(Self {
            db: Arc::new(db),
            rt,
        }))
    }

    /// Synchronous open with default settings (database = "sessions").
    ///
    /// Environment variables override defaults:
    /// - SURREAL_URL: WebSocket URL (default: ws://localhost:8000)
    /// - SURREAL_NAMESPACE: Namespace (default: ec)
    /// - SURREAL_DATABASE: Database name (default: sessions)
    /// - SURREAL_USERNAME: Username (default: root)
    /// - SURREAL_PASSWORD: Password (default: root)
    pub fn open_default() -> Result<Arc<Self>, AgentError> {
        Self::open(&env_or_default("SURREAL_DATABASE", DEFAULT_DATABASE))
    }
}
