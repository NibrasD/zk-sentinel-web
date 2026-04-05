
#[derive(Debug, Clone)]
pub struct VerifierInfo {
    pub functions: Vec<VerifierFunction>,
    pub has_nullifier_mapping: bool,
    pub has_reentrancy_guard: bool,
}

#[derive(Debug, Clone)]
pub struct VerifierFunction {
    pub name: String,
    pub takes_proof: bool,
    pub writes_storage: bool,
    pub checks_used: bool,
    pub calls_external: bool,
}

pub fn extract_verifier_info(sol_source: &str) -> VerifierInfo {
    let has_nullifier_mapping = sol_source.contains("mapping(bytes32 => bool)") || 
                                sol_source.contains("mapping(uint256 => bool)");
    let has_reentrancy_guard = sol_source.contains("ReentrancyGuard") || 
                               sol_source.contains("nonReentrant");
                               
    let mut functions = Vec::new();
    
    // Simple regex-like extraction
    let lines: Vec<&str> = sol_source.lines().collect();
    let mut in_function = false;
    let mut current_func = VerifierFunction {
        name: String::new(),
        takes_proof: false,
        writes_storage: false,
        checks_used: false,
        calls_external: false,
    };
    
    for line in lines {
        let line = line.trim();
        if line.starts_with("function ") {
            if in_function {
                functions.push(current_func.clone());
            }
            in_function = true;
            
            // Extract name
            let parts: Vec<&str> = line.split('(').collect();
            if parts.len() > 0 {
                let name_part = parts[0].replace("function ", "");
                current_func.name = name_part.trim().to_string();
            }
            
            current_func.takes_proof = line.contains("proof") || line.contains("bytes calldata");
            current_func.writes_storage = false;
            current_func.checks_used = false;
            current_func.calls_external = false;
        } else if in_function {
            if line.contains(" = true") || line.contains(" = false") || line.contains("push(") {
                current_func.writes_storage = true;
            }
            if line.contains("require(!") || line.contains("if (") {
                // Heuristic for checking if a proof is used
                if line.contains("used") || line.contains("nullifier") {
                    current_func.checks_used = true;
                }
            }
            if line.contains(".call{") || line.contains(".transfer(") || line.contains(".send(") {
                current_func.calls_external = true;
            }
            if line == "}" {
                functions.push(current_func.clone());
                in_function = false;
            }
        }
    }
    
    if in_function {
        functions.push(current_func);
    }
    
    VerifierInfo {
        functions,
        has_nullifier_mapping,
        has_reentrancy_guard,
    }
}
