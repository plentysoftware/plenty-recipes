# household-release: success

- commit: 5dcebddae528e97004e2553eac611feba30d30c3
- ref: main
- run: https://github.com/plentysoftware/plenty-recipes/actions/runs/52193738537
- time: 2026-12-28T00:45:46Z

## Errors
```
```
## End of the log
```
Note: Recompile with -Xlint:deprecation for details.

> Task :shell:mergeReleaseGeneratedProguardFiles
> Task :shell:exportReleaseConsumerProguardFiles
> Task :app:parseReleaseLocalResources
> Task :app:generateReleaseRFile
> Task :shell:bundleLibCompileToJarRelease
> Task :app:javaPreCompileRelease
> Task :app:compileReleaseKotlin NO-SOURCE
> Task :app:compileReleaseJavaWithJavac
> Task :shell:prepareReleaseArtProfile
> Task :app:mergeReleaseArtProfile
> Task :app:mapReleaseSourceSetPaths
> Task :shell:writeReleaseAarMetadata
> Task :app:checkReleaseAarMetadata
> Task :app:compileReleaseNavigationResources
> Task :app:createReleaseCompatibleScreenManifests
> Task :app:extractDeepLinksRelease
> Task :shell:extractDeepLinksRelease
> Task :app:mergeReleaseResources
> Task :shell:mapReleaseSourceSetPaths
> Task :shell:compileReleaseLibraryResources

> Task :shell:processReleaseManifest
/home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:139:9-140:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:139 to replace other declarations but no other declaration present

> Task :app:processReleaseMainManifest
/home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/android/app/src/main/AndroidManifest.xml:7:86-119 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processReleaseManifest
> Task :app:processReleaseManifestForPackage
> Task :shell:bundleLibRuntimeToJarRelease
> Task :app:extractProguardFiles
> Task :app:compressReleaseJavaRes NO-SOURCE
> Task :shell:compressReleaseJavaRes NO-SOURCE
> Task :app:mergeReleaseJavaResource
> Task :app:mergeReleaseStartupProfile
> Task :app:generateReleaseAssets UP-TO-DATE
> Task :shell:generateReleaseAssets UP-TO-DATE
> Task :shell:mergeReleaseAssets
> Task :app:mergeReleaseAssets
> Task :app:compressReleaseAssets
> Task :app:extractReleaseVersionControlInfo
> Task :shell:createFullJarRelease
> Task :shell:extractProguardFiles
> Task :app:processReleaseResources
> Task :shell:generateReleaseLintModel
> Task :app:mergeReleaseGeneratedProguardFiles
> Task :shell:prepareLintJarForPublish
> Task :app:generateReleaseLintVitalReportModel
> Task :shell:checkReleaseAarMetadata
> Task :app:expandReleaseArtProfileWildcards
> Task :shell:extractDeepLinksForAarRelease
> Task :shell:extractReleaseAnnotations
> Task :shell:mergeReleaseConsumerProguardFiles
> Task :shell:mergeReleaseJavaResource
> Task :shell:syncReleaseLibJars
> Task :shell:bundleReleaseLocalLintAar
> Task :shell:lintVitalAnalyzeRelease
> Task :shell:writeReleaseLintModelMetadata
> Task :app:lintVitalAnalyzeRelease
> Task :shell:generateReleaseLintVitalModel
> Task :app:lintVitalReportRelease
> Task :app:lintVitalRelease
> Task :app:collectReleaseDependencies
> Task :app:sdkReleaseDependencyData
> Task :app:writeReleaseAppMetadata
> Task :app:writeReleaseSigningConfigVersions
> Task :shell:stripReleaseDebugSymbols NO-SOURCE
> Task :shell:copyReleaseJniLibsProjectAndLocalJars
> Task :shell:bundleReleaseAar
> Task :shell:mergeReleaseResources
> Task :shell:verifyReleaseResources
> Task :shell:assembleRelease
> Task :app:minifyReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryRelease
> Task :app:compileReleaseArtProfile
> Task :app:optimizeReleaseResources

> Task :app:packageRelease
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createReleaseApkListingFileRedirect
> Task :app:assembleRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798418038752.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 50s
83 actionable tasks: 83 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
- screenshots allowed in org.plentysoftware.recipes before its first start (su)
Screen: normal, 1080x2400, text 1x (set up by the workflow)

## Plenty Connect app first

- screenshots allowed in org.plentysoftware.connect before its first start (su)

## light

- Settings > Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["s1:HAp9kvTGRqhHd5Qfr-5sKYg9YlS2qa1FofDnO8tax_CO-q5Ucg", "dev_gDTdpSUG.", "removed", null], ["s1:R8p3DszVbbUJkObg0j0oQ9_8FXsRkYaM8H8SJvrNOWu-Hlv2Ylg", "dev_oztCYPaL.", "on", null], ["s1:T2EDI9RFG4cR0hZzHnHxGZ1vuo2TjFs3BPx84gL4OlOVPfws3WqQffagfaBzlJVPsND2fQuk", "dev_5xGQ4ljH.", "on", null]], "records": {"recipes": {"dev_5xGQ4ljH.": 1, "dev_oztCYPaL.": 1}, "mealplan": {"dev_5xGQ4ljH.": 1, "dev_oztCYPaL.": 1}}}
- screenshots allowed in org.plentysoftware.recipes before its first start (su)
- uninstalled and installed again: {"devices": [["s1:HAp9kvTGRqhHd5Qfr-5sKYg9YlS2qa1FofDnO8tax_CO-q5Ucg", "dev_gDTdpSUG.", "removed", null], ["s1:R8p3DszVbbUJkObg0j0oQ9_8FXsRkYaM8H8SJvrNOWu-Hlv2Ylg", "dev_oztCYPaL.", "on", null], ["s1:T2EDI9RFG4cR0hZzHnHxGZ1vuo2TjFs3BPx84gL4OlOVPfws3WqQffagfaBzlJVPsND2fQuk", "dev_5xGQ4ljH.", "on", null]], "records": {"recipes": {"dev_5xGQ4ljH.": 1, "dev_oztCYPaL.": 1}, "mealplan": {"dev_5xGQ4ljH.": 1, "dev_oztCYPaL.": 1}}}
3 problems
```
