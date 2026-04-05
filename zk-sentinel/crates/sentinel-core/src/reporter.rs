use crate::{SentinelError, Severity, Vulnerability};
use std::fs::File;
use std::io::Write;

pub trait Reporter {
    fn report(&self, findings: &[Vulnerability]) -> crate::Result<()>;
}

pub struct TextReporter {
    pub file_name: String,
}

impl Reporter for TextReporter {
    fn report(&self, findings: &[Vulnerability]) -> crate::Result<()> {
        println!("ZK-Sentinel Analysis Report");
        println!("File: {}", self.file_name);
        println!("Timestamp: {}", chrono::Utc::now().to_rfc3339());
        println!("==================================================");
        
        if findings.is_empty() {
            println!("No vulnerabilities found. Great job!");
            return Ok(());
        }
        
        let mut critical = 0;
        let mut high = 0;
        let mut medium = 0;
        let mut low = 0;
        let mut info = 0;
        
        for finding in findings {
            match finding.severity {
                Severity::Critical => critical += 1,
                Severity::High => high += 1,
                Severity::Medium => medium += 1,
                Severity::Low => low += 1,
                Severity::Info => info += 1,
            }
            
            println!("┌─ [{:?}] {:?}", finding.severity, finding.kind);
            println!("│  Location: {}", finding.location);
            println!("│  Description: {}", finding.description);
            if let Some(poc) = &finding.poc_witness {
                println!("│  PoC Witness: {:?}", poc);
            }
            println!("└─");
        }
        
        println!("==================================================");
        println!("Summary:");
        println!("Critical: {}", critical);
        println!("High: {}", high);
        println!("Medium: {}", medium);
        println!("Low: {}", low);
        println!("Info: {}", info);
        
        Ok(())
    }
}

pub struct JsonReporter {
    pub out_file: Option<String>,
}

impl Reporter for JsonReporter {
    fn report(&self, findings: &[Vulnerability]) -> crate::Result<()> {
        let json = serde_json::to_string_pretty(findings)
            .map_err(|e| SentinelError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
            
        if let Some(path) = &self.out_file {
            let mut file = File::create(path).map_err(SentinelError::IoError)?;
            file.write_all(json.as_bytes()).map_err(SentinelError::IoError)?;
        } else {
            println!("{}", json);
        }
        
        Ok(())
    }
}

pub struct SarifReporter {
    pub out_file: Option<String>,
}

impl Reporter for SarifReporter {
    fn report(&self, findings: &[Vulnerability]) -> crate::Result<()> {
        // Simplified SARIF generation
        let mut results = Vec::new();
        for finding in findings {
            let level = match finding.severity {
                Severity::Critical | Severity::High => "error",
                Severity::Medium => "warning",
                _ => "note",
            };
            
            let result = serde_json::json!({
                "ruleId": format!("{:?}", finding.kind),
                "level": level,
                "message": {
                    "text": finding.description
                },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": {
                            "uri": finding.location
                        }
                    }
                }]
            });
            results.push(result);
        }
        
        let sarif = serde_json::json!({
            "$schema": "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/master/Schemata/sarif-schema-2.1.0.json",
            "version": "2.1.0",
            "runs": [{
                "tool": {
                    "driver": {
                        "name": "ZK-Sentinel",
                        "informationUri": "https://github.com/zk-sentinel/zk-sentinel",
                        "rules": []
                    }
                },
                "results": results
            }]
        });
        
        let json = serde_json::to_string_pretty(&sarif)
            .map_err(|e| SentinelError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e)))?;
            
        if let Some(path) = &self.out_file {
            let mut file = File::create(path).map_err(SentinelError::IoError)?;
            file.write_all(json.as_bytes()).map_err(SentinelError::IoError)?;
        } else {
            println!("{}", json);
        }
        
        Ok(())
    }
}
