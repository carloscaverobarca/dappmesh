use crate::commands::{CmdOp, Exec, CMD_OPS};
use crate::validation::perform_check;
use anyhow::Result;
use cargo_run_bin::{binary, metadata};
use std::collections::HashMap;
use std::error::Error;
use tokio::task::JoinSet;

#[allow(dead_code)]
pub async fn install_all() -> std::result::Result<(), Box<dyn Error>> {
	let cmd_ops = &CMD_OPS;

	let mut final_tasks: JoinSet<()> = JoinSet::new();

	final_tasks.spawn(gen_tasks(cmd_ops));

	while final_tasks.join_next().await.is_some() {}

	Ok(())
}

#[allow(dead_code)]
async fn gen_tasks(op_map: &HashMap<&CmdOp, Exec>) {
	let mut tasks: JoinSet<String> = JoinSet::new();

	for (key, _) in op_map.iter() {
		tasks.spawn(perform_check(**key));
	}

	while let Some(res) = tasks.join_next().await {
		let result = res.map_err(|e| format!("{}", e)).unwrap();
		println!("{}", result)
	}
}
pub async fn cargo_binaries() -> Result<()> {
	let packages = metadata::get_binary_packages()?;

	for p in packages.iter() {
		binary::install(p.clone())?;
	}

	Ok(())
}
