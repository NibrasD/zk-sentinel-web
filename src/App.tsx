import { useState, useRef } from "react";
import { 
  ShieldAlert, 
  UploadCloud, 
  FileCode2, 
  Settings, 
  Play, 
  CheckCircle2, 
  AlertTriangle, 
  XCircle, 
  Terminal,
  Loader2,
  FileText
} from "lucide-react";
import { motion, AnimatePresence } from "motion/react";

export default function App() {
  const [circuitFile, setCircuitFile] = useState<File | null>(null);
  const [solidityFile, setSolidityFile] = useState<File | null>(null);
  const [fuzz, setFuzz] = useState(false);
  const [fuzzRounds, setFuzzRounds] = useState("10000");
  const [failOn, setFailOn] = useState("critical,high");
  
  const [isScanning, setIsScanning] = useState(false);
  const [scanResult, setScanResult] = useState<any>(null);
  const [rawOutput, setRawOutput] = useState<string | null>(null);
  const [viewMode, setViewMode] = useState<"ui" | "raw">("ui");

  const circuitInputRef = useRef<HTMLInputElement>(null);
  const solidityInputRef = useRef<HTMLInputElement>(null);

  const handleScan = async () => {
    if (!circuitFile) return;
    
    setIsScanning(true);
    setScanResult(null);
    setRawOutput(null);

    const formData = new FormData();
    formData.append("circuit", circuitFile);
    if (solidityFile) {
      formData.append("solidity", solidityFile);
    }
    formData.append("fuzz", fuzz.toString());
    formData.append("fuzzRounds", fuzzRounds);
    formData.append("outputFormat", "json");
    formData.append("failOn", failOn);

    try {
      const res = await fetch("/api/scan", {
        method: "POST",
        body: formData,
      });
      
      let data;
      const contentType = res.headers.get("content-type");
      if (contentType && contentType.includes("application/json")) {
        data = await res.json();
      } else {
        const text = await res.text();
        if (!res.ok) {
          // If it's an HTML error page (like 502 Bad Gateway or 413 Payload Too Large from a proxy)
          if (text.trim().startsWith("<")) {
            throw new Error(`Server returned an error page (HTTP ${res.status}). This might be due to a file size limit or server crash.`);
          }
          throw new Error(`Server error: ${text}`);
        }
        // If it's a successful response but not JSON, try to parse it anyway or wrap it
        try {
          data = JSON.parse(text);
        } catch (e) {
          data = { rawOutput: text };
        }
      }
      
      if (!res.ok) {
        throw new Error(data.error ? `${data.error}: ${data.details || ''}` : "Server error");
      }
      
      if (data.result) {
        setScanResult(data.result);
      }
      if (data.rawOutput) {
        setRawOutput(data.rawOutput);
      }
      if (!data.result && data.rawOutput) {
        setViewMode("raw");
      } else {
        setViewMode("ui");
      }
    } catch (err: any) {
      console.error(err);
      setRawOutput(`Failed to connect to the scanning server. Error: ${err.message}`);
      setViewMode("raw");
    } finally {
      setIsScanning(false);
    }
  };

  return (
    <div className="min-h-screen bg-slate-950 text-slate-200 font-sans selection:bg-emerald-500/30">
      {/* Header */}
      <header className="border-b border-slate-800 bg-slate-900/50 backdrop-blur-md sticky top-0 z-10">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-16 flex items-center justify-between">
          <div className="flex items-center gap-3">
            <div className="w-8 h-8 rounded-lg bg-emerald-500/20 flex items-center justify-center border border-emerald-500/30">
              <ShieldAlert className="w-5 h-5 text-emerald-400" />
            </div>
            <h1 className="text-xl font-bold tracking-tight text-white">ZK-Sentinel</h1>
          </div>
          <div className="flex items-center gap-4 text-sm font-medium text-slate-400">
            <a href="https://github.com/NibrasD/zk-sentinel-web" target="_blank" rel="noreferrer" className="hover:text-white transition-colors">GitHub</a>
          </div>
        </div>
      </header>

      <main className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-8">
          
          {/* Left Column: Configuration */}
          <div className="lg:col-span-4 space-y-6">
            
            {/* File Uploads */}
            <div className="bg-slate-900 border border-slate-800 rounded-xl p-5 shadow-sm">
              <h2 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
                <FileCode2 className="w-5 h-5 text-emerald-400" />
                Target Files
              </h2>
              
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium text-slate-400 mb-1.5">Circuit File (.circom, .nr) <span className="text-red-400">*</span></label>
                  <div 
                    onClick={() => circuitInputRef.current?.click()}
                    className={`border-2 border-dashed rounded-lg p-4 text-center cursor-pointer transition-colors ${circuitFile ? 'border-emerald-500/50 bg-emerald-500/5' : 'border-slate-700 hover:border-slate-500 bg-slate-800/50'}`}
                  >
                    <input 
                      type="file" 
                      ref={circuitInputRef} 
                      className="hidden" 
                      accept=".circom,.nr"
                      onChange={(e) => setCircuitFile(e.target.files?.[0] || null)}
                    />
                    {circuitFile ? (
                      <div className="flex items-center justify-center gap-2 text-emerald-400 font-medium">
                        <CheckCircle2 className="w-4 h-4" />
                        <span className="truncate max-w-[200px]">{circuitFile.name}</span>
                      </div>
                    ) : (
                      <div className="flex flex-col items-center gap-1 text-slate-400">
                        <UploadCloud className="w-6 h-6 mb-1 text-slate-500" />
                        <span className="text-sm">Click to upload circuit</span>
                      </div>
                    )}
                  </div>
                </div>

                <div>
                  <label className="block text-sm font-medium text-slate-400 mb-1.5">Solidity Verifier (.sol) <span className="text-slate-500 text-xs font-normal">(Optional)</span></label>
                  <div 
                    onClick={() => solidityInputRef.current?.click()}
                    className={`border-2 border-dashed rounded-lg p-4 text-center cursor-pointer transition-colors ${solidityFile ? 'border-emerald-500/50 bg-emerald-500/5' : 'border-slate-700 hover:border-slate-500 bg-slate-800/50'}`}
                  >
                    <input 
                      type="file" 
                      ref={solidityInputRef} 
                      className="hidden" 
                      accept=".sol"
                      onChange={(e) => setSolidityFile(e.target.files?.[0] || null)}
                    />
                    {solidityFile ? (
                      <div className="flex items-center justify-center gap-2 text-emerald-400 font-medium">
                        <CheckCircle2 className="w-4 h-4" />
                        <span className="truncate max-w-[200px]">{solidityFile.name}</span>
                      </div>
                    ) : (
                      <div className="flex flex-col items-center gap-1 text-slate-400">
                        <FileText className="w-6 h-6 mb-1 text-slate-500" />
                        <span className="text-sm">Click to upload verifier</span>
                      </div>
                    )}
                  </div>
                </div>
              </div>
            </div>

            {/* Settings */}
            <div className="bg-slate-900 border border-slate-800 rounded-xl p-5 shadow-sm">
              <h2 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
                <Settings className="w-5 h-5 text-emerald-400" />
                Analysis Settings
              </h2>
              
              <div className="space-y-5">
                <div className="flex items-center justify-between">
                  <div>
                    <label className="text-sm font-medium text-slate-200">Mutation Fuzzer</label>
                    <p className="text-xs text-slate-500 mt-0.5">Detect hidden under-constrained bugs</p>
                  </div>
                  <button 
                    onClick={() => setFuzz(!fuzz)}
                    className={`w-11 h-6 rounded-full transition-colors relative ${fuzz ? 'bg-emerald-500' : 'bg-slate-700'}`}
                  >
                    <span className={`absolute top-1 left-1 bg-white w-4 h-4 rounded-full transition-transform ${fuzz ? 'translate-x-5' : 'translate-x-0'}`} />
                  </button>
                </div>

                {fuzz && (
                  <motion.div 
                    initial={{ opacity: 0, height: 0 }}
                    animate={{ opacity: 1, height: 'auto' }}
                    className="space-y-2"
                  >
                    <label className="block text-sm font-medium text-slate-400">Fuzzing Rounds</label>
                    <input 
                      type="number" 
                      value={fuzzRounds}
                      onChange={(e) => setFuzzRounds(e.target.value)}
                      className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm text-white focus:outline-none focus:border-emerald-500 focus:ring-1 focus:ring-emerald-500 transition-all"
                    />
                  </motion.div>
                )}

                <div className="space-y-2">
                  <label className="block text-sm font-medium text-slate-400">Fail On Severities</label>
                  <input 
                    type="text" 
                    value={failOn}
                    onChange={(e) => setFailOn(e.target.value)}
                    className="w-full bg-slate-950 border border-slate-700 rounded-lg px-3 py-2 text-sm text-white focus:outline-none focus:border-emerald-500 focus:ring-1 focus:ring-emerald-500 transition-all"
                    placeholder="critical,high,medium"
                  />
                </div>
              </div>
            </div>

            <button 
              onClick={handleScan}
              disabled={!circuitFile || isScanning}
              className="w-full bg-emerald-600 hover:bg-emerald-500 disabled:bg-slate-800 disabled:text-slate-500 disabled:cursor-not-allowed text-white font-semibold py-3 px-4 rounded-xl flex items-center justify-center gap-2 transition-all shadow-lg shadow-emerald-900/20"
            >
              {isScanning ? (
                <>
                  <Loader2 className="w-5 h-5 animate-spin" />
                  Scanning...
                </>
              ) : (
                <>
                  <Play className="w-5 h-5" />
                  Run Security Scan
                </>
              )}
            </button>

          </div>

          {/* Right Column: Results */}
          <div className="lg:col-span-8">
            <div className="bg-slate-900 border border-slate-800 rounded-xl shadow-sm h-full min-h-[600px] flex flex-col overflow-hidden">
              
              {/* Results Header */}
              <div className="border-b border-slate-800 px-5 py-4 flex items-center justify-between bg-slate-900/80">
                <h2 className="text-lg font-semibold text-white flex items-center gap-2">
                  <Terminal className="w-5 h-5 text-slate-400" />
                  Scan Results
                </h2>
                
                {(scanResult || rawOutput) && (
                  <div className="flex items-center gap-3">
                    <div className="flex bg-slate-950 rounded-lg p-1 border border-slate-800">
                      {scanResult && (
                        <button 
                          onClick={() => setViewMode("ui")}
                          className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors ${viewMode === "ui" ? 'bg-slate-800 text-white' : 'text-slate-400 hover:text-slate-200'}`}
                        >
                          Dashboard
                        </button>
                      )}
                      <button 
                        onClick={() => setViewMode("raw")}
                        className={`px-3 py-1.5 text-xs font-medium rounded-md transition-colors ${viewMode === "raw" ? 'bg-slate-800 text-white' : 'text-slate-400 hover:text-slate-200'}`}
                      >
                        Raw Output
                      </button>
                    </div>
                  </div>
                )}
              </div>

              {/* Results Content */}
              <div className="flex-1 p-5 overflow-y-auto">
                {!isScanning && !scanResult && !rawOutput && (
                  <div className="h-full flex flex-col items-center justify-center text-slate-500 space-y-4">
                    <ShieldAlert className="w-16 h-16 opacity-20" />
                    <p className="text-center max-w-sm">
                      Upload your circuit files and configure the scan settings to begin analyzing for vulnerabilities.
                    </p>
                  </div>
                )}

                {isScanning && (
                  <div className="h-full flex flex-col items-center justify-center text-emerald-500 space-y-4">
                    <Loader2 className="w-12 h-12 animate-spin" />
                    <p className="text-slate-400 font-medium animate-pulse">Analyzing constraints and generating proofs...</p>
                  </div>
                )}

                {!isScanning && viewMode === "ui" && scanResult && (
                  <motion.div 
                    initial={{ opacity: 0, y: 10 }}
                    animate={{ opacity: 1, y: 0 }}
                    className="space-y-6"
                  >
                    {/* Summary Cards */}
                    <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                      <div className="bg-slate-950 border border-slate-800 rounded-xl p-4 flex flex-col justify-center">
                        <span className="text-slate-400 text-sm font-medium mb-1">Target</span>
                        <span className="text-white font-mono text-sm truncate">{scanResult.target}</span>
                      </div>
                      
                      <div className="bg-slate-950 border border-slate-800 rounded-xl p-4 flex flex-col justify-center relative overflow-hidden">
                        <div className="absolute top-0 right-0 w-16 h-16 bg-red-500/10 rounded-bl-full" />
                        <span className="text-slate-400 text-sm font-medium mb-1">Vulnerabilities</span>
                        <div className="flex items-baseline gap-2">
                          <span className="text-2xl font-bold text-white">{scanResult.vulnerabilities?.length || 0}</span>
                          <span className="text-xs font-medium text-red-400 bg-red-400/10 px-2 py-0.5 rounded-full">Issues Found</span>
                        </div>
                      </div>

                      {scanResult.fuzzing && (
                        <div className="bg-slate-950 border border-slate-800 rounded-xl p-4 flex flex-col justify-center">
                          <span className="text-slate-400 text-sm font-medium mb-1">Fuzzer Stats</span>
                          <div className="flex justify-between items-end">
                            <div>
                              <span className="text-xl font-bold text-white">{scanResult.fuzzing.mutations_tested}</span>
                              <span className="text-xs text-slate-500 ml-1">mutations</span>
                            </div>
                            <div className="text-right">
                              <span className="text-sm font-bold text-emerald-400">{scanResult.fuzzing.bugs_found}</span>
                              <span className="text-xs text-slate-500 ml-1">bugs</span>
                            </div>
                          </div>
                        </div>
                      )}
                    </div>

                    {/* Vulnerability List */}
                    <div>
                      <h3 className="text-sm font-bold text-slate-300 uppercase tracking-wider mb-4">Detected Vulnerabilities</h3>
                      
                      {scanResult.vulnerabilities?.length === 0 && (!scanResult.solidity_checks || scanResult.solidity_checks.length === 0) ? (
                        <div className="bg-emerald-500/10 border border-emerald-500/20 rounded-xl p-6 flex flex-col items-center justify-center text-center">
                          <CheckCircle2 className="w-10 h-10 text-emerald-400 mb-2" />
                          <h4 className="text-emerald-400 font-semibold">No Vulnerabilities Found</h4>
                          <p className="text-emerald-400/70 text-sm mt-1">Your circuit appears to be secure against known attack vectors.</p>
                        </div>
                      ) : (
                        <div className="space-y-4">
                          {scanResult.vulnerabilities?.map((vuln: any, idx: number) => (
                            <VulnerabilityCard key={`vuln-${idx}`} vuln={vuln} />
                          ))}
                          
                          {scanResult.solidity_checks?.map((vuln: any, idx: number) => (
                            <VulnerabilityCard key={`sol-${idx}`} vuln={vuln} isSolidity />
                          ))}
                        </div>
                      )}
                    </div>
                  </motion.div>
                )}

                {!isScanning && viewMode === "raw" && rawOutput && (
                  <motion.div 
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    className="h-full"
                  >
                    <pre className="bg-slate-950 border border-slate-800 rounded-xl p-4 text-xs font-mono text-slate-300 overflow-x-auto h-full whitespace-pre-wrap">
                      {rawOutput}
                    </pre>
                  </motion.div>
                )}
              </div>
            </div>
          </div>

        </div>
      </main>
    </div>
  );
}

function VulnerabilityCard({ vuln, isSolidity = false }: { vuln: any, isSolidity?: boolean, key?: string | number }) {
  const severity = vuln?.severity || 'Medium';
  const isCritical = severity.toLowerCase() === 'critical';
  const isHigh = severity.toLowerCase() === 'high';
  
  const badgeColor = isCritical 
    ? 'bg-red-500/10 text-red-400 border-red-500/20' 
    : isHigh 
      ? 'bg-orange-500/10 text-orange-400 border-orange-500/20'
      : 'bg-yellow-500/10 text-yellow-400 border-yellow-500/20';

  const iconColor = isCritical ? 'text-red-400' : isHigh ? 'text-orange-400' : 'text-yellow-400';

  return (
    <div className="bg-slate-950 border border-slate-800 rounded-xl p-5 hover:border-slate-700 transition-colors">
      <div className="flex items-start justify-between mb-3">
        <div className="flex items-center gap-3">
          {isCritical ? <XCircle className={`w-5 h-5 ${iconColor}`} /> : <AlertTriangle className={`w-5 h-5 ${iconColor}`} />}
          <h4 className="text-white font-semibold">{vuln?.name || 'Unknown Issue'}</h4>
          {isSolidity && (
            <span className="text-[10px] font-bold uppercase tracking-wider bg-blue-500/10 text-blue-400 px-2 py-0.5 rounded-full border border-blue-500/20">
              Solidity
            </span>
          )}
        </div>
        <span className={`text-xs font-bold uppercase tracking-wider px-2.5 py-1 rounded-full border ${badgeColor}`}>
          {severity}
        </span>
      </div>
      
      <p className="text-slate-400 text-sm mb-4 leading-relaxed">
        {vuln?.description || 'No description provided.'}
      </p>
      
      <div className="bg-slate-900 rounded-lg p-3 border border-slate-800 flex items-center gap-2">
        <FileCode2 className="w-4 h-4 text-slate-500" />
        <code className="text-xs font-mono text-slate-300">{vuln?.location || 'Unknown location'}</code>
      </div>
    </div>
  );
}
