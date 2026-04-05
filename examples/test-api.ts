import fs from "fs";
import path from "path";

async function test() {
  const form = new FormData();
  const fileContent = fs.readFileSync(path.join(process.cwd(), "test.circom"));
  const blob = new Blob([fileContent], { type: "application/octet-stream" });
  form.append("circuit", blob, "test.circom");
  form.append("fuzz", "true");
  form.append("fuzzRounds", "10000");
  form.append("outputFormat", "json");
  form.append("failOn", "critical,high");

  try {
    const res = await fetch("http://localhost:3000/api/scan", {
      method: "POST",
      body: form,
    });
    const text = await res.text();
    console.log("Response:", text);
  } catch (err) {
    console.error("Error:", err);
  }
}

test();
