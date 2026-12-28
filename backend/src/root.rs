//! The Resource's folder: `avatars/<id>.json` and the pictures made from them in `pictures/`.

use rp_applet_guest::{Ctx, MethodError};
use serde_json::{json, Value};
use std::cell::RefCell;

pub type R = Result<Value, MethodError>;

/// `localFs.appendBytes` takes a JSON number per byte: small pieces keep the memory low.
const WRITE_CHUNK: usize = 64 * 1024;

/// The code of every refusal to open the folder. The page waits, tries again and says what is
/// wrong (`page/lib/folder.ts`); nothing has been read or written yet when a method answers it.
pub const NOT_OPEN: &str = "folder_not_open";

/// The folder, opened for this one call. A grant is never kept for the next call: RightPlace gives
/// a new one when the Applet is updated, built again or moved.
pub struct Root<'a> {
    pub ctx: &'a Ctx,
    grant: RefCell<String>,
}

impl<'a> Root<'a> {
    pub fn open(ctx: &'a Ctx) -> Result<Self, MethodError> {
        Ok(Self { ctx, grant: RefCell::new(open(ctx)?) })
    }

    fn call(&self, operation: &str, path: &str, extra: Value) -> R {
        let name = format!("localFs.resourceRoot.{operation}");
        let params = || {
            let mut params = json!({ "rootGrantId": *self.grant.borrow(), "path": path });
            if let Value::Object(fields) = &extra {
                for (key, value) in fields {
                    params[key] = value.clone();
                }
            }
            params
        };
        match self.ctx.op(&name, params()) {
            // The grant ended between two steps: open the folder again, once, and go on. Every
            // operation here can be done twice.
            Err(error) if error.code == "stale_context" => {
                let renewed = open(self.ctx)?;
                self.grant.replace(renewed);
                Ok(self.ctx.op(&name, params())?)
            }
            answer => Ok(answer?),
        }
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

fn open(ctx: &Ctx) -> Result<String, MethodError> {
    let opened = ctx
        .op("localFs.openResourceRoot", json!({ "profileId": "avatar-files" }))
        .map_err(|error| MethodError::coded(NOT_OPEN, format!("RightPlace did not open the avatars' folder: {}", error.message)))?;
    opened["rootGrantId"].as_str().map(str::to_owned).ok_or_else(|| MethodError::coded(NOT_OPEN, "RightPlace did not open the avatars' folder."))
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

/// Where a file of the folder is: its project, and its path inside the project's folder. RightPlace
/// tells an Applet no path of this computer; `rprp project get <projectId>` tells an agent the rest.
pub fn place(ctx: &Ctx, resource_id: &str, path: &str) -> Result<(Value, String), MethodError> {
    let config = ctx.op("resource.getConfig", json!({ "resourceId": resource_id }))?;
    let folder = config["folderPath"].as_str().map(|f| f.trim_end_matches(['/', '\\'])).filter(|f| !f.is_empty()).ok_or_else(|| MethodError::new("This Avatar Maker has no folder."))?;
    let resource = ctx.op("resources.get", json!({ "id": resource_id }))?;
    Ok((resource["projectId"].clone(), format!("{folder}/{path}")))
}
