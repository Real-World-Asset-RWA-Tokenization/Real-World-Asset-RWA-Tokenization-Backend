use anyhow::{Context, Result};
use serde_json::{json, Value};

pub struct SorobanRpc {
    pub rpc_url: String,
    pub _network_passphrase: String,
    client: reqwest::blocking::Client,
}

impl SorobanRpc {
    pub fn new(rpc_url: &str, network_passphrase: &str) -> Self {
        Self {
            rpc_url: rpc_url.to_string(),
            _network_passphrase: network_passphrase.to_string(),
            client: reqwest::blocking::Client::new(),
        }
    }

    fn json_rpc(&self, method: &str, params: Value) -> Result<Value> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": method,
            "params": params,
        });

        let resp = self
            .client
            .post(&self.rpc_url)
            .json(&body)
            .send()
            .context("RPC request failed")?;

        let result: Value = resp.json().context("RPC response parse failed")?;

        if let Some(err) = result.get("error") {
            anyhow::bail!("RPC error: {}: {}", method, err);
        }

        Ok(result["result"].clone())
    }

    pub fn get_latest_ledger(&self) -> Result<Value> {
        self.json_rpc("getLatestLedger", json!({}))
    }

    /// Simulate a read-only contract invocation
    pub fn simulate(&self, contract_id: &str, function: &str, args: &[Value]) -> Result<Value> {
        let args_hex: Vec<String> = args.iter().map(|a| self.value_to_hex(a)).collect();

        let params = json!({
            "transaction": {
                "sourceAccount": "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                "fee": 100,
                "memo": "",
                "operations": [{
                    "body": {
                        "type": "invokeHostFunction",
                        "invokeHostFunctionOp": {
                            "hostFunction": {
                                "type": "invoke_contract",
                                "function": function,
                                "parameters": args_hex,
                                "contractId": contract_id,
                            },
                            "auth": [],
                        },
                    }
                }],
                    "ledgerBounds": {
                        "min": 0,
                        "max": 4294967295u64,
                    },
                "seqNum": 0,
                "cond": {
                    "time": {
                        "min": 0,
                        "max": 0,
                    }
                },
            }
        });

        self.json_rpc("simulateTransaction", params)
    }

    /// Perform a read-only query by simulating and returning the decoded result
    pub fn query(&self, contract_id: &str, function: &str, args: &[(&str, &str)]) -> Result<Value> {
        let rpc_args: Vec<Value> = args
            .iter()
            .map(|(ty, val)| {
                json!({
                    "type": ty,
                    "value": val,
                })
            })
            .collect();

        let result = self.simulate(contract_id, function, &rpc_args)?;

        if let Some(results) = result["results"].as_array() {
            if let Some(first) = results.first() {
                return Ok(first["xdr"].clone());
            }
        }
        anyhow::bail!("no simulation result for {}", function);
    }

    fn value_to_hex(&self, val: &Value) -> String {
        match val {
            Value::String(s) => {
                // Encode string as SCVal: Symbol or String
                hex::encode(s.as_bytes())
            }
            Value::Number(n) => {
                let i: i128 = n.as_i64().unwrap_or(0) as i128;
                let mut buf = Vec::with_capacity(16);
                buf.extend_from_slice(&i.to_be_bytes());
                hex::encode(&buf)
            }
            _ => "00".to_string(),
        }
    }
}
