// Wireguard Device

use super::WireguardDevice;
use crate::gen::OrgFreedesktopNetworkManagerDeviceWireGuard;
use crate::Error;

pub trait Wireguard {
    fn public_key(&self) -> Result<Vec<u8>, Error>;
    fn listen_port(&self) -> Result<u16, Error>;
    fn fw_mark(&self) -> Result<u32, Error>;
}

impl<'a> Wireguard for WireguardDevice<'a> {
    fn public_key(&self) -> Result<Vec<u8>, Error> {
        Ok(proxy!(self).public_key()?)
    }

    fn listen_port(&self) -> Result<u16, Error> {
        Ok(proxy!(self).listen_port()?)
    }

    fn fw_mark(&self) -> Result<u32, Error> {
        Ok(proxy!(self).fw_mark()?)
    }
}
