# screens: failure

- commit: 5a69eaba484465ea5c9384e700b30e4a3193e8ed
- ref: main
- run: https://github.com/d-plenty/plenty-recipes/actions/runs/47115422208
- time: 2026-12-03T13:34:58Z

## Errors
```
FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/plenty-recipes/plenty-recipes/build.gradle.kts' line: 1

* What went wrong:
Plugin [id: 'com.android.application', version: '9.5.1', apply: false] was not found in any of the following sources:

- Gradle Core Plugins (plugin is not in 'org.gradle' namespace)
- Included Builds (None of the included builds contain this plugin)
```
## End of the log
```
Fetching distribution.
Downloading https://services.gradle.org/distributions/gradle-9.8.2-bin.zip
..............10%..............20%...............30%..............40%...............50%..............60%...............70%..............80%...............90%..............100%

Welcome to Gradle 9.8.2!

Here are the highlights of this release:
 - Java 27 support
 - Maven mirror settings reuse
 - Linked problem locations in build output

For more details see https://docs.gradle.org/9.8.2/release-notes.html

To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
Type-safe project accessors is an incubating feature.
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1796304882695.json

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/plenty-recipes/plenty-recipes/build.gradle.kts' line: 1

* What went wrong:
Plugin [id: 'com.android.application', version: '9.5.1', apply: false] was not found in any of the following sources:

- Gradle Core Plugins (plugin is not in 'org.gradle' namespace)
- Included Builds (None of the included builds contain this plugin)
- Plugin Repositories (could not resolve plugin artifact 'com.android.application:com.android.application.gradle.plugin:9.5.1')
  Searched in the following repositories:
    Gradle Central Plugin Repository
    Google
    MavenRepo

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 23s
```
