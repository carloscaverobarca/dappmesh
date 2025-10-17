use lazy_static::lazy_static;
use maplit::hashmap;
use std::collections::HashMap;
use std::hash::Hash;
use strum_macros::EnumString;

#[derive(Eq, PartialEq, Hash, Debug, Copy, Clone, EnumString, strum_macros::Display)]
pub enum CmdOp {
	AccessToGHRC,
	DockerInstalled,
	BuildxInstalled,
	BubblewrapInstalled,
	KubernetesRunning,
	DockerRunning,
	KubectlInstalled,
	CargoMakeInstalled,
	CargoVetInstalled,
	CargoACLInstalled,
	CargoDenyInstalled,
	CargoBinstall,
	CargoRunBin,
}

// Removed unused CargoOp in favor of direct checks via CmdOp

const ACCESS_TO_GHRC_CMD: &str =
	"echo $GHRC_TOKEN | docker login ghcr.io -u $(git config --global user.name) --password-stdin";

pub(crate) type Check = &'static str;
pub(crate) type Suggestion = &'static str;
pub(crate) type Exec = (Check, Suggestion);

lazy_static! {
	pub static ref CMD_OPS: HashMap<&'static CmdOp, Exec> = hashmap! {
		&CmdOp::BubblewrapInstalled => ("apt list | grep bubblewrap","sudo apt install -y bubblewrap"), //probably not needed
		&CmdOp::AccessToGHRC => (ACCESS_TO_GHRC_CMD, "make sure to export your token: 'export GHRC_TOKEN=YOUR_TOKEN'"),
		&CmdOp::DockerInstalled => ("docker --help", "install docker"),
		&CmdOp::BuildxInstalled => ("docker buildx --help", "install buildx"),
		//&CmdOp::DockerRunning => ("docker ps", "start docker"),//TODO change
		&CmdOp::KubectlInstalled => ("kubectl --help", "install kubernetes"),
		&CmdOp::KubernetesRunning => ("kubectl get nodes", "start kubernetes"),
		&CmdOp::CargoMakeInstalled => ("cargo make --help", "run 'cargo bin -i'"),
		&CmdOp::CargoVetInstalled => ("cargo vet --help", "run 'cargo bin -i'"),
		&CmdOp::CargoACLInstalled => ("cargo acl --help","run 'cargo bin -i''"),
		&CmdOp::CargoDenyInstalled => ("cargo acl --help", "run 'cargo bin -i'"),
		&CmdOp::CargoBinstall => ("cargo binstall --help", "run 'cargo install cargo-binstall'"),
		&CmdOp::CargoRunBin => ("cargo bin --help", "run 'cargo install cargo-run-bin'"),

	};

	// No cargo-specific ops currently

}
