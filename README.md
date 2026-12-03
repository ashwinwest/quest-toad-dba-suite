<h1 align="center">Quest Toad Dba Suite - Database Administration Toolkit for Windows 10/11</h1>

<p align="center"><i>Quest Toad Dba Suite is a Windows desktop toolkit for database administrators who manage SQL Server, Oracle, and other enterprise database platforms. It bundles schema comparison, SQL tuning, instance monitoring, and backup automation into one connected workspace. It is aimed at DBAs and data platform teams who need to see across many instances from a single machine.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ea580c?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Quest Toad Dba Suite on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ashwinwest.github.io/quest-toad-dba-suite/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Quest Toad Dba Suite

Quest Toad Dba Suite is a commercial database administration suite from Quest Software, built as a collection of Toad desktop tools that share a common launcher and a common connection model. What separates it from single-purpose query tools is that schema comparison, SQL optimization, monitoring, and backup scheduling are designed to work on the same set of connections rather than as separate installs with separate credential stores. The suite is a paid product with a trial, and it is distributed as a Windows installer rather than as a command-line package.

The suite was built for the daily reality of a DBA who owns several servers and several database platforms at once. On Windows it works against local and remote instances, reads and writes SQL scripts and schema definition files, and keeps credentials and connection profiles in a local repository. It sits alongside whatever editors and ticketing tools the team already uses, and it complements them rather than replacing them, which is why teams often keep it open on a second monitor while they work in their usual IDE.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit), version 1809 or later | Windows 11 (64-bit), current release |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| Network | LAN or VPN access to target database servers | Low-latency connection to production and staging instances |
| Storage | 4 GB free for installation | 20 GB free on an SSD for install, logs, and cached scripts |
| Database access | Client libraries for the target platform | Matching native client and ODBC drivers for each platform managed |

## What It Does

* Compares the schema of two databases and produces a synchronization script showing exactly which objects differ.
* Analyzes SQL statements and suggests rewrites, missing indexes, and execution plan improvements.
* Monitors instance health, waits, blocking, and resource usage from a dashboard that refreshes on a schedule.
* Schedules and runs backup jobs across registered instances, with retention rules and verification checks.
* Stores connection profiles and credentials in a local repository so the same servers are available across every Toad module.
* Generates schema and data comparison reports that can be saved, diffed, or attached to change requests.
* Automates repetitive maintenance scripts across a group of instances from a single job definition.

## Why It's Useful

The hardest part of schema work is rarely writing the change itself. It is proving that the change you are about to deploy matches what is already in staging, and that it does not silently drop an index or a constraint that production depends on. A schema comparison that produces a readable diff script turns that from an act of faith into something you can review line by line before it runs.

Query tuning has a similar shape. An execution plan is not hard to read if you already know what you are looking for, but finding the one statement out of several hundred that is causing the slowdown is the slow part. Having the optimizer suggestions and the plan in the same window as the connection you are already using saves the back-and-forth of copying SQL into a separate tool and reconnecting.

Monitoring and backup are the parts of the job that go wrong quietly. A job that stopped running three weeks ago, a backup chain with a gap, an instance that has been waiting on the same lock for an hour, none of these announce themselves. A dashboard that aggregates across instances, and a backup scheduler that verifies what it wrote, means the DBA finds out from the tool rather than from a user complaint.

## Getting Started

1. Run the Quest Toad Dba Suite installer on your Windows 10 or 11 machine and complete the setup wizard, accepting the default install path unless you have a reason to change it.
2. Launch the Toad launcher from the Start menu and pick the module you want to work in first, such as the schema comparison tool or the SQL optimizer.
3. Open the connection dialog and add one server, choosing the platform from the dropdown and entering the host, port, and credentials, then test the connection before saving it.
4. In the module you opened, select the newly saved connection and pick the two schemas or the single script you want to work with.
5. Run the first comparison or analysis and review the generated script or plan in the results pane before applying or saving anything.

## Common Tasks

**Compare staging and production schemas.** Open the schema comparison module, choose the staging database as the source and production as the target, and run the comparison. The results pane lists each differing object with a generated script you can review, save, or execute.

**Find the slowest queries on an instance.** Connect to the instance in the SQL optimizer, load the statement or the workload you want to examine, and let it analyze the plan. Suggested indexes and rewrites appear alongside the original statement so you can compare them directly.

**Schedule a nightly backup across several servers.** Register the instances in the backup module, create a job that targets the group, set the destination and retention, and enable the schedule. The job list shows the last run and verification status for each instance.

**Check what changed on an instance overnight.** Open the monitoring dashboard for the instance and look at the wait and blocking summary for the last 24 hours. The chart shows when the spike started, and the drill-down lists the sessions and statements involved.

## FAQ

### Can Quest Toad Dba Suite manage Oracle and SQL Server from the same install?

Yes. The suite ships with modules for multiple platforms, and connection profiles are stored in a shared repository, so a single launcher can open sessions against Oracle and SQL Server instances without a separate install for each.

### Does schema comparison work on live production databases without locking them?

The comparison reads catalog metadata rather than table data by default, so it can run against a production instance without holding locks on user tables. Data comparison, when you enable it, is a separate step and should be scheduled with care.

### Can the backup module verify that a backup is restorable?

The backup job includes a verification step that reads the backup set back and checks it, and the job history records the result. This catches truncated or corrupt backup files before they are needed in a recovery.

### Does the monitoring dashboard keep historical data, or only show current activity?

The dashboard retains a rolling window of collected metrics on the local machine so you can review activity from earlier in the day or the previous night, rather than only the live state of the instance.

## Notes

Quest Toad Dba Suite is a commercial product of Quest Software. Toad and Quest are trademarks of Quest Software Inc. or its affiliates. Windows is a trademark of Microsoft Corporation. Other product names mentioned are the property of their respective owners.