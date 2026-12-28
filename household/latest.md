# household: success

- commit: 2e8118418b0d41d7b9cbbfd24b97ebe3fff53aaf
- ref: main
- run: https://github.com/plentysoftware/plenty-recipes/actions/runs/52210606316
- time: 2026-12-28T02:55:44Z

## Errors
```
```
## End of the log
```
> Task :shell:packageDebugResources
> Task :app:parseDebugLocalResources
> Task :shell:parseDebugLocalResources
> Task :app:generateDebugRFile
> Task :shell:generateDebugRFile
> Task :shell:compileDebugKotlin NO-SOURCE
> Task :shell:javaPreCompileDebug
> Task :app:javaPreCompileDebug

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :shell:mergeDebugAssets
> Task :shell:bundleLibCompileToJarDebug
> Task :app:mergeDebugAssets
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugAssets
> Task :app:generateDebugGlobalSynthetics
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:checkDebugDuplicateClasses
> Task :app:desugarDebugFileDependencies
> Task :shell:bundleLibRuntimeToDirDebug
> Task :app:mergeExtDexDebug
> Task :shell:writeDebugAarMetadata
> Task :app:checkDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources
> Task :app:mergeDebugResources
> Task :app:mergeLibDexDebug
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug
> Task :shell:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources

> Task :shell:processDebugManifest
/home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:139:9-140:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:139 to replace other declarations but no other declaration present

> Task :app:mergeDebugJniLibFolders

> Task :app:processDebugMainManifest
/home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/android/app/src/main/AndroidManifest.xml:7:86-119 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processDebugManifest
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :app:processDebugManifestForPackage
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:mergeDebugNativeLibs

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_connect.so. Run with --info option to learn more.

> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :app:processDebugResources
> Task :shell:extractDebugAnnotations
> Task :app:dexBuilderDebug
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :app:mergeProjectDexDebug
> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798425889318.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 19s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
- screenshots allowed in org.plentysoftware.recipes.debug before its first start (run-as)
Screen: normal, 1080x2400, text 1x (set up by the workflow)

## Plenty Connect app first

- screenshots allowed in org.plentysoftware.connect.debug before its first start (run-as)

## light

- Settings > Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["s1:A72dk8lnlVQ6kQRqBoSXLlfEa7z9rAVFBFf_IsXpmI8805DjiQ", "dev_tJGu7AVX.", "removed", null], ["s1:dS0a9MY269CZZ3KHEkHm5QU7Vx8-q1n8Xnv5rZqGeznaVbEn9NU", "dev_PHdhIDaQ.", "on", null], ["s1:wpeB3lCYdDteVB-0K6PTL42aJxVMYA8efyrZG2_WzwEBbZXOQ23V91EqgXvMCl-nZggcvwW9", "dev_V5NVO6a8.", "on", null]], "records": {"recipes": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}, "mealplan": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}}}
- screenshots allowed in org.plentysoftware.recipes.debug before its first start (run-as)
- uninstalled and installed again: {"devices": [["s1:A72dk8lnlVQ6kQRqBoSXLlfEa7z9rAVFBFf_IsXpmI8805DjiQ", "dev_tJGu7AVX.", "removed", null], ["s1:dS0a9MY269CZZ3KHEkHm5QU7Vx8-q1n8Xnv5rZqGeznaVbEn9NU", "dev_PHdhIDaQ.", "on", null], ["s1:wpeB3lCYdDteVB-0K6PTL42aJxVMYA8efyrZG2_WzwEBbZXOQ23V91EqgXvMCl-nZggcvwW9", "dev_V5NVO6a8.", "on", null]], "records": {"recipes": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}, "mealplan": {"dev_PHdhIDaQ.": 1, "dev_V5NVO6a8.": 1}}}
3 problems
```
