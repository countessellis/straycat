use std::{
  process::{Child,Command,Stdio},
};

use crate::strayconfig::*;

///////////// StrayCmd

pub struct StrayCmd;

impl StrayCmd {
  pub fn connect(cfg: &StrayConfig) -> Option<Child> {
    if let Some(ref execute) = cfg.execute {
      let mut cmd = Command::new(execute);
      if let Some(ref exec_args) = cfg.exec_args {
        let mut parts = exec_args.splitn(2, ' ');
        let flag = parts.next();
        let payload = parts.next();
        #[cfg(unix)]
        {
          if let Some(flag) = flag {
            cmd.arg(flag);
          }
          if let Some(payload) = payload {
            cmd.arg(payload);
          }
        }
        #[cfg(windows)]
        {
          use std::os::windows::process::CommandExt;
          let is_cmd = command.to_ascii_lowercase().ends_with("cmd.exe") || command.eq_ignore_ascii_case("cmd");
          if let Some(flag) = flag { cmd.arg(flag); }
          if let Some(payload) = payload {
            if is_cmd {
              cmd.raw_arg(payload);
            } else {
              cmd.arg(payload);
            }
          }
        }
      };
      match cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn() {
        Ok(cmd) => Some(cmd),
        Err(err)  => {
          log::error!("Failed to start command '{}': {}",execute,err);
          None
        },
      }
    } else { None }
  }
}
