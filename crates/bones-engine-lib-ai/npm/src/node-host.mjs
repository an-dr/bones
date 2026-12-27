import fs from "node:fs";
import os from "node:os";
import path from "node:path";

function mapError(error) {
  const code = error && typeof error === "object" ? error.code : undefined;
  let kind = "io";
  if (code === "ENOENT") kind = "not-found";
  else if (code === "EEXIST") kind = "already-exists";
  else if (code === "ENOTSUP" || code === "EOPNOTSUPP") kind = "unsupported";
  return {
    kind,
    message: error instanceof Error ? error.message : String(error),
  };
}

function entryKindFromStats(stats) {
  if (stats.isSymbolicLink()) return "link";
  if (stats.isDirectory()) return "dir";
  return "file";
}

/**
 * Creates a Node.js implementation of the `bones:lib-ai/host` interface.
 *
 * @param {{ allowLinks?: boolean, homeDir?: string | null }} [options]
 */
export function createNodeHost(options = {}) {
  const allowLinks = options.allowLinks ?? true;
  const customHome = options.homeDir;
  const isWindows = process.platform === "win32";

  return {
    getPathStyle() {
      return isWindows ? "windows" : "posix";
    },

    homeDir() {
      if (customHome !== undefined) {
        return customHome ?? undefined;
      }
      return os.homedir() || undefined;
    },

    stat(targetPath) {
      try {
        return entryKindFromStats(fs.statSync(targetPath));
      } catch (error) {
        if (error && error.code === "ENOENT") return undefined;
        throw mapError(error);
      }
    },

    symlinkStat(targetPath) {
      try {
        return entryKindFromStats(fs.lstatSync(targetPath));
      } catch (error) {
        if (error && error.code === "ENOENT") return undefined;
        throw mapError(error);
      }
    },

    readBytes(targetPath) {
      try {
        return new Uint8Array(fs.readFileSync(targetPath));
      } catch (error) {
        throw mapError(error);
      }
    },

    writeBytes(targetPath, content) {
      try {
        fs.writeFileSync(targetPath, content);
      } catch (error) {
        throw mapError(error);
      }
    },

    copyPermissions(fromPath, toPath) {
      if (!fs.existsSync(fromPath)) {
        return;
      }
      try {
        const { mode } = fs.statSync(fromPath);
        fs.chmodSync(toPath, mode);
      } catch (error) {
        if (!isWindows) {
          throw mapError(error);
        }
      }
    },

    createDirAll(targetPath) {
      try {
        fs.mkdirSync(targetPath, { recursive: true });
      } catch (error) {
        throw mapError(error);
      }
    },

    readDir(targetPath) {
      try {
        return fs.readdirSync(targetPath, { withFileTypes: true }).map((entry) => ({
          name: entry.name,
          kind: entry.isSymbolicLink()
            ? "link"
            : entry.isDirectory()
              ? "dir"
              : "file",
        }));
      } catch (error) {
        throw mapError(error);
      }
    },

    removeFile(targetPath) {
      try {
        fs.unlinkSync(targetPath);
      } catch (error) {
        throw mapError(error);
      }
    },

    removeDir(targetPath) {
      try {
        fs.rmdirSync(targetPath);
      } catch (error) {
        throw mapError(error);
      }
    },

    removeDirAll(targetPath) {
      try {
        fs.rmSync(targetPath, { recursive: true, force: true });
      } catch (error) {
        throw mapError(error);
      }
    },

    rename(fromPath, toPath) {
      try {
        fs.renameSync(fromPath, toPath);
      } catch (error) {
        throw mapError(error);
      }
    },

    canonicalize(targetPath) {
      try {
        return fs.realpathSync(targetPath);
      } catch (error) {
        throw mapError(error);
      }
    },

    absolute(targetPath) {
      return path.resolve(targetPath);
    },

    readLink(targetPath) {
      if (!allowLinks) return undefined;
      try {
        return fs.readlinkSync(targetPath);
      } catch {
        return undefined;
      }
    },

    createDirLink(target, link) {
      if (!allowLinks) {
        throw {
          kind: "unsupported",
          message: "folder links are not supported by this host; use copy instead",
        };
      }
      try {
        fs.symlinkSync(target, link, isWindows ? "junction" : "dir");
      } catch (error) {
        throw mapError(error);
      }
    },

    removeDirLink(link) {
      if (!allowLinks) {
        throw {
          kind: "unsupported",
          message: "folder links are not supported by this host",
        };
      }
      try {
        if (isWindows) {
          fs.rmdirSync(link);
        } else {
          fs.unlinkSync(link);
        }
      } catch (error) {
        throw mapError(error);
      }
    },
  };
}
