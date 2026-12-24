# Platforms

This page says where gefe is supported, which Rust version it needs, and where the platforms differ. The decision behind it is [ADR-0036](../adr/0036-platforms-and-rust-version.md).

## Supported platforms

| Platform | Processor | Where the gates run in CI |
|---|---|---|
| Linux | x86-64 | `ubuntu-26.04` |
| macOS | aarch64 | `macos-26` |
| Windows | x86-64 | `windows-2025` |

"Supported" means the same on each of the three. Every gate that tests how gefe behaves runs on each of them with every push: the lints, every test in a debug and in a release build, and the build and the tests with the minimum Rust version. No release is cut while a gate fails on one of them.

Linux is the reference, and the word means three things only:

- Work on a milestone starts there. A milestone is accepted when its gates have passed on all three.
- The numbers that decide something are measured there, because one machine gives numbers that can be compared.
- A gate that examines the code, and not a platform, runs once, on Linux: the formatting, the checks of the supply chain, the documentation, and the build without the standard library. So do the runs under the interpreter, once for each of their two targets.

[Development](../project/development.md) says what runs in CI, and where a run is read.

## The minimum Rust version

gefe builds with Rust **1.89** and every later version. The manifests state the number, and CI builds and tests with it at every push, on each of the three platforms.

The number is the lowest that the design needs. What holds it at 1.89 are the file locks of the standard library, which the commands of governed execution and of review use.

It is looked at again at the end of every milestone and at every release. It does not change within a version line, so a patch release never surprises a user, and the changelog names every change. Nothing is promised about how far behind the current compiler it stays.

## Differences between the platforms

No difference between the platforms is silent. A row says what differs, where, why, since which version, and whether it is a property of the platform or a defect that will be closed.

### In gefe

None is known. No code of the crates is compiled for one platform only, and every test gives the same result on the three.

### In the tools of development

These rows concern someone who works on gefe, and not someone who uses it. A self-test that a row names is skipped on that platform, and the row is the reason.

| What differs | Where | Why | Since | Kind |
|---|---|---|---|---|
| The guard of heavy runs reads no temperature, and so pauses nothing for heat. It says so, and applies its other rules | macOS, Windows | The reading comes from the sensors that Linux shows under `/sys/class` | 0.1.0 | A property of the platform |
| The guard of heavy runs cannot pause a run at all | Windows | A pause is a signal of POSIX to the run and to everything that it started | 0.1.0 | A property of the platform |
| The guard of heavy runs reads no load of the machine, and so does not wait for the machine to come to rest. It says so | Windows | The system has no load average | 0.1.0 | A property of the platform |
| The guard lowers the priority of a run for reading and writing too only where the program `ionice` exists | macOS, Windows | That program belongs to Linux | 0.1.0 | A property of the platform |
| A heavy run is not bound to half of the processors. Cargo and the test harness are told the number of jobs all the same | macOS, Windows | Only Linux binds a process to processors | 0.1.0 | A property of the platform |
| A run and what it started are ended by `taskkill` for the tree of processes, and not by a signal to the group | Windows | Windows has no groups and sessions of processes of that kind | 0.1.0 | A property of the platform |
| The gate before a push does not compare the mode of a file with the commit | Windows | The system keeps no mode that says whether a file may be run | 0.1.0 | A property of the platform |
| The gate before a push compares a link of the commit as a file that holds the place it points to | Windows | That is how git writes a link there where the copy has no right to make links. The commit of gefe holds no link | 0.1.0 | A property of the platform |
| The peak of memory of a stress run is read from another counter on each platform. On Linux a reading is never below the peak of the script that started the program | Linux, macOS, Windows | Each system counts the memory of a process in its own way | 0.1.0 | A property of the platform |
| A gate passes other variables on to what it runs. The table `PASSED_ON` in `tools/gate.py` names them for each platform, each with its reason | Linux, macOS, Windows | Each system finds its programs, its folders and its linker through variables of its own | 0.1.0 | A property of the platform |

The self-tests of the tools run on each platform as the first step of the gate `rules`. All of them run on Linux. These do not run elsewhere:

| Self-tests that are skipped | Where | Why |
|---|---|---|
| That a run is bound to at most half the cores | macOS, Windows | The row above on the processors: a run is bound there on Linux only |
| That a file whose name differs from a committed one in case only is a new file | macOS, Windows | The file system of the runner takes the two names for one, so the two files cannot lie side by side there |
| That a run is paused above the threshold, that it is held before the guard says so and is not left held by a line that cannot be written, and that what it started in another group is paused with it; that a run has the lowest priority | Windows | The rows above on the temperature and on the pause. The priority is set there, and is read in another way than the test reads it |
| That a child in another group is ended with its parent, and that a request to end a script ends its child, also where the request comes twice | Windows | The row above on `taskkill`: there is no group to send a signal to |
| That a file is compared with its mode, also where git was told not to look at it | Windows | The row above on the mode of a file |
| That a link in the place of a file or of a folder of the commit is seen, and that a file of settings which is a link to nothing is refused | Windows | A test can make a link there only with a right of its own. The code that looks for a link also knows the junctions of Windows, and a self-test with a stand-in holds that on each platform |
| That a file with a colon or a line break in its name is handled | Windows | Such a name cannot exist there |
| That a file which cannot be read is named by the gate before a push, and is taken by the check of the pinned files as one that it cannot vouch for | Windows | The test closes a file to its owner by its mode |
| That a change which a program that watches the files for git does not report is seen | Windows | The stand-in of that program in the test is a script of a POSIX shell. The gate switches such a program off in the same way on each platform |

On the runners of CI that is two self-tests on macOS and twenty-three on Windows. Four further self-tests, those of the gate `miri` that start processes, leave one part out on Windows: that the processes which the gate ended are gone. They hold there that no such process came to its own end. A machine on which a test cannot make a link skips one more. A skipped self-test is no difference in what gefe does. It is listed because a claim that is tested on two platforms is not shown on the third.
