 🧠 Brainstorming: Merkle - The Ultimate Provisioning Tool

  Core Concepts

  1. State-Based Architecture (from Terraform)
  - Track desired vs actual state in a state file
  - Store resource metadata, dependencies, and execution history
  - Enable plan/apply workflow - see changes before applying
  - Support state locking for team collaboration

  2. Simple Execution Model (from Ansible)
  - YAML-based playbooks for easy readability
  - Agentless architecture (SSH/API based)
  - Idempotent operations
  - Rich module ecosystem

  3. Rollback & Time-Travel
  - Store state snapshots after each successful apply
  - Tag state versions (like git commits)
  - Rollback to any previous state
  - Diff between any two states