# ZK Circuit Security Scanner

A modern, full-stack web application designed to analyze Zero-Knowledge (ZK) circuits (`.circom`) and their associated Solidity verifier contracts (`.sol`) for security vulnerabilities. 

This tool provides a clean, responsive interface for developers and security researchers to upload their circuits, configure fuzzing parameters, and view detailed vulnerability reports.

## ✨ Features

- **Multi-File Upload**: Support for uploading both `.circom` circuit files and `.sol` verifier contracts.
- **Configurable Fuzzing**: Toggle fuzzing on/off and configure the number of fuzzing rounds.
- **Severity Thresholds**: Set failure thresholds based on vulnerability severity (Critical, High, Medium, Low).
- **Interactive Dashboard**: A beautiful, animated UI to view scan results, categorized by severity.
- **Raw Output View**: Switch to a raw JSON output view for advanced analysis or integration with other tools.
- **Robust Error Handling**: Gracefully handles file upload limits, server errors, and invalid file formats.

## 🛠️ Tech Stack

- **Frontend**: React 18, Vite, Tailwind CSS, Framer Motion (for animations), Lucide React (for icons).
- **Backend**: Node.js, Express, Multer (for handling `multipart/form-data` file uploads).
- **Language**: TypeScript across the entire stack.

## 🚀 Getting Started

### Prerequisites

Make sure you have [Node.js](https://nodejs.org/) (v18 or higher) installed on your machine.

### Installation

1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd <repository-directory>
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

### Running Locally (Development)

To start the development server (which runs both the Vite frontend and the Express backend concurrently using `tsx`):

```bash
npm run dev
```

The application will be available at `http://localhost:3000`.

### Building for Production

To build the application for production:

```bash
npm run build
```

To start the production server:

```bash
npm start
```

## 📁 Project Structure

```text
├── src/
│   ├── App.tsx          # Main React application component
│   ├── main.tsx         # React entry point
│   └── index.css        # Global Tailwind CSS styles
├── server.ts            # Express backend server & scanning logic
├── package.json         # Project dependencies and scripts
├── vite.config.ts       # Vite configuration
└── tailwind.config.js   # Tailwind CSS configuration
```

## 🔍 How it Works (Backend Simulation)

Currently, the backend (`server.ts`) simulates the scanning process of a ZK security tool. It parses the uploaded files and returns mock vulnerabilities based on common ZK pitfalls (e.g., Under-Constrained Signals, Missing Range Checks, Weak Public Inputs). 

To integrate this with a real scanning engine (like `circomspect` or a custom Python/Rust fuzzer), you can modify the `/api/scan` route in `server.ts` to spawn a child process (`child_process.exec`) that runs your CLI tool against the uploaded files in the `uploads/` directory.

## 📄 License

This project is open-source and available under the MIT License.
