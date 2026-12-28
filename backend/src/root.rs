//! The Resource's folder: `avatars/<id>.json` and the pictures made from them in `pictures/`.

use rp_applet_guest::{Ctx, MethodError};
use serde_json::{json, Value};

pub type R = Result<Value, MethodError>;

/// `localFs.appendBytes` takes a JSON number per byte: small pieces keep the memory low.
const WRITE_CHUNK: usize = 64 * 1024;

pub struct Root<'a> {
    pub ctx: &'a Ctx,
    grant: String,
}

impl<'a> Root<'a> {
    pub fn open(ctx: &'a Ctx) -> Result<Self, MethodError> {
        let opened = ctx.op("localFs.openResourceRoot", json!({ "profileId": "avatar-files" }))?;
        let grant = opened["rootGrantId"].as_str().ok_or_else(|| MethodError::new("The avatars' folder is unavailable."))?.to_owned();
        Ok(Self { ctx, grant })
    }

    fn call(&self, operation: &str, path: &str, extra: Value) -> R {
        let mut params = json!({ "rootGrantId": self.grant, "path": path });
        if let Value::Object(fields) = extra {
            for (key, value) in fields {
                params[key] = value;
            }
        }
        Ok(self.ctx.op(&format!("localFs.resourceRoot.{operation}"), params)?)
    }

    pub fn exists(&self, path: &str) -> Result<bool, MethodError> {
        Ok(self.call("exists", path, json!({}))?.as_bool().unwrap_or(false))
    }

    pub fn read(&self, path: &str) -> Result<String, MethodError> {
        Ok(match self.call("readText", path, json!({}))? {
            Value::String(text) => text,
            other => other["content"].as_str().unwrap_or_default().to_owned(),
        })
    }

    fn ensure_parent(&self, path: &str) -> Result<(), MethodError> {
        if let Some((parent, _)) = path.rsplit_once('/') {
            if !self.exists(parent)? {
                self.call("mkdir", parent, json!({}))?;
            }
        }
        Ok(())
    }

    pub fn write(&self, path: &str, content: &str) -> Result<(), MethodError> {
        self.ensure_parent(path)?;
        self.call("writeText", path, json!({ "content": content, "overwrite": true }))?;
        Ok(())
    }

    pub fn write_bytes(&self, path: &str, bytes: &[u8]) -> Result<(), MethodError> {
        self.ensure_parent(path)?;
        let lease = self.call("leaseFile", path, json!({ "access": "write" }))?;
        write_lease(self.ctx, json!({ "leaseId": lease["leaseId"], "overwrite": true }), bytes)
    }

    pub fn trash(&self, path: &str) -> Result<(), MethodError> {
        if self.exists(path)? {
            self.call("trash", path, json!({}))?;
        }
        Ok(())
    }

    /// Names of the files directly in `path`; none when the folder is absent.
    pub fn files(&self, path: &str) -> Result<Vec<String>, MethodError> {
        if !self.exists(path)? {
            return Ok(Vec::new());
        }
        let entries = self.call("listEntries", path, json!({ "options": {} }))?;
        Ok(entries
            .as_array()
            .into_iter()
            .flatten()
            .filter(|entry| entry["type"] == "file")
            .filter_map(|entry| entry["name"].as_str().map(str::to_owned))
            .collect())
    }
}

/// Write a whole file through a lease this call holds; the target changes only at the commit.
pub fn write_lease(ctx: &Ctx, begin: Value, bytes: &[u8]) -> Result<(), MethodError> {
    if !begin["leaseId"].is_string() {
        return Err(MethodError::new("The picture's file could not be opened."));
    }
    let opened = ctx.op("localFs.beginWrite", begin)?;
    let session = opened["sessionId"].as_str().ok_or_else(|| MethodError::new("The picture could not be saved."))?.to_owned();
    let written = (|| -> Result<(), MethodError> {
        for piece in bytes.chunks(WRITE_CHUNK) {
            ctx.op("localFs.appendBytes", json!({ "sessionId": session, "bytes": piece }))?;
        }
        ctx.op("localFs.commitWrite", json!({ "sessionId": session }))?;
        Ok(())
    })();
    if written.is_err() {
        let _ = ctx.op("localFs.abortWrite", json!({ "sessionId": session }));
    }
    written
}

/// The folder's full path: `folderPath` of the Resource, under its project's folder.
pub fn full_path(ctx: &Ctx, resource_id: &str) -> Result<String, MethodError> {
    let config = ctx.op("resource.getConfig", json!({ "resourceId": resource_id }))?;
    let folder = config["folderPath"].as_str().filter(|f| !f.trim().is_empty()).ok_or_else(|| MethodError::new("This Avatar Maker has no folder."))?;
    if folder.starts_with(['/', '\\']) || folder.as_bytes().get(1) == Some(&b':') {
        return Ok(folder.to_owned());
    }
    let resource = ctx.op("resources.get", json!({ "id": resource_id }))?;
    let projects = ctx.op("projects.list", json!({}))?;
    let project = projects
        .as_array()
        .into_iter()
        .flatten()
        .find(|p| p["id"] == resource["projectId"])
        .and_then(|p| p["folderPath"].as_str())
        .filter(|p| !p.is_empty())
        .ok_or_else(|| MethodError::new("The project folder was not found."))?;
    Ok(join(project, folder))
}

pub fn join(base: &str, relative: &str) -> String {
    let windows = base.contains('\\') && !base.contains('/');
    let relative = if windows { relative.replace('/', "\\") } else { relative.to_owned() };
    format!("{}{}{relative}", base.trim_end_matches(['/', '\\']), if windows { '\\' } else { '/' })
}
