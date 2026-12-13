
///////////// StrayTelnet Contants

const IAC: u8  = 255; // 0xFF: Interpret As Command
const DONT: u8 = 254; // 0xFE
const DO: u8   = 253; // 0xFD
const WONT: u8 = 252; // 0xFC
const WILL: u8 = 251; // 0xFB
const SB: u8   = 250; // 0xFA: Subnegotiation Begin
const SE: u8   = 240; // 0xF0: Subnegotiation End


///////////// StrayTelnetState

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum TelnetState {
  Normal,
  Iac,
  Negotiate(u8),
  Subnegotiation,
  SubnegotiationIac,
}

///////////// StrayTelnet

pub struct StrayTelnet {
  state: TelnetState,
}

impl StrayTelnet {
  pub fn new() -> Self {
    Self { state: TelnetState::Normal }
  }

  pub fn process(&mut self, input: &[u8], clean_out: &mut Vec<u8>, reply_out: &mut Vec<u8>) {
    for &b in input {
      match self.state {
        TelnetState::Normal => if b == IAC { self.state = TelnetState::Iac; } else { clean_out.push(b); },
        TelnetState::Iac => match b {
          IAC => {
            clean_out.push(IAC);
            self.state = TelnetState::Normal;
          },
          DO|DONT|WILL|WONT => self.state = TelnetState::Negotiate(b),
          SB => self.state = TelnetState::Subnegotiation,
          _ => self.state = TelnetState::Normal,
        },
        TelnetState::Negotiate(cmd) => {
          match cmd {
            DO => reply_out.extend_from_slice(&[IAC,WONT,b]),
            WILL => reply_out.extend_from_slice(&[IAC,DONT,b]),
            DONT | WONT => {},
            _ => {},
          }
          self.state = TelnetState::Normal;
        },
        TelnetState::Subnegotiation => if b == IAC { self.state = TelnetState::SubnegotiationIac; },
        TelnetState::SubnegotiationIac => if b == SE { self.state = TelnetState::Normal; } else if b != IAC { self.state = TelnetState::Subnegotiation; },
      }
    }
  }
}
