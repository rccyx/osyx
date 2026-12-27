use zbus::OwnedObjectPath;

#[zbus::proxy(
    interface = "net.reactivated.Fprint.Manager",
    default_service = "net.reactivated.Fprint",
    default_path = "/net/reactivated/Fprint/Manager"
)]
pub(super) trait Manager {
    fn get_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
}

#[zbus::proxy(
    interface = "net.reactivated.Fprint.Device",
    default_service = "net.reactivated.Fprint"
)]
pub(super) trait Device {
    fn list_enrolled_fingers(
        &self,
        username: &str,
    ) -> zbus::Result<Vec<String>>;
    fn claim(&self, username: &str) -> zbus::Result<()>;
    fn release(&self) -> zbus::Result<()>;
    #[expect(
        clippy::collection_is_never_read,
        reason = "zbus unwraps Option<()> in the generated flagged call"
    )]
    #[zbus(allow_interactive_auth)]
    fn enroll_start(&self, finger_name: &str) -> zbus::Result<()>;
    fn enroll_stop(&self) -> zbus::Result<()>;
    fn verify_start(&self, finger_name: &str) -> zbus::Result<()>;
    fn verify_stop(&self) -> zbus::Result<()>;
    #[expect(
        clippy::collection_is_never_read,
        reason = "zbus unwraps Option<()> in the generated flagged call"
    )]
    #[zbus(allow_interactive_auth)]
    fn delete_enrolled_finger(
        &self,
        finger_name: &str,
    ) -> zbus::Result<()>;

    #[zbus(property, name = "name")]
    fn name(&self) -> zbus::Result<String>;
    #[zbus(property, name = "scan-type")]
    fn scan_type(&self) -> zbus::Result<String>;
    #[zbus(
        property(emits_changed_signal = "false"),
        name = "num-enroll-stages"
    )]
    fn num_enroll_stages(&self) -> zbus::Result<i32>;

    #[zbus(signal)]
    fn enroll_status(
        &self,
        result: &str,
        done: bool,
    ) -> zbus::Result<()>;
    #[zbus(signal)]
    fn verify_finger_selected(
        &self,
        finger_name: &str,
    ) -> zbus::Result<()>;

    #[zbus(signal)]
    fn verify_status(
        &self,
        result: &str,
        done: bool,
    ) -> zbus::Result<()>;
}
