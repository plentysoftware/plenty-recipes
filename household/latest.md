# household: success

- commit: 5dcebddae528e97004e2553eac611feba30d30c3
- ref: main
- run: https://github.com/plentysoftware/plenty-recipes/actions/runs/52193738537
- time: 2026-12-28T00:46:02Z

## Errors
```
```
## End of the log
```
> Task :shell:extractDeepLinksDebug
> Task :shell:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders

> Task :shell:processDebugManifest
/home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:139:9-140:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:139 to replace other declarations but no other declaration present

> Task :shell:mergeDebugJniLibFolders

> Task :app:processDebugMainManifest
/home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/android/app/src/main/AndroidManifest.xml:7:86-119 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processDebugManifest
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:processDebugManifestForPackage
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
> Task :shell:mergeDebugConsumerProguardFiles
> Task :app:mergeProjectDexDebug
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
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1798417903314.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-recipes/plenty-recipes/.household/plenty-connect/app/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 31s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
- screenshots allowed in org.plentysoftware.recipes.debug before its first start (run-as)
Screen: normal, 1080x2400, text 1x (set up by the workflow)

## Plenty Connect app first

- screenshots allowed in org.plentysoftware.connect.debug before its first start (run-as)

## light

- Settings > Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect > Scan the QR code: opened a dialog
- Settings > Plenty Connect > Join Plenty Connect > Paste: changed something on the page
- Settings > Plenty Connect > Join Plenty Connect > Join: changed something on the page
- Settings > Other ways to sync: opened a new screen
- Settings > Other ways to sync > Sync with another device, Off: opened a new screen
- Settings > Other ways to sync > Sync with another device, Off > Pair a device: opened a new screen
- Settings > Other ways to sync > Sync through a folder, Off: opened a new screen
- Settings > Other ways to sync > Sync through a folder, Off > Choose folder, None: opened another app (com.google.android.documentsui)
- Settings > Other ways to sync > Sync through a folder, Off > Lock the sync files, With the backup password: changed something on the page
- Settings > Your data: opened a new screen
- Settings > Your data > Choose what to export: opened a new screen
- Settings > Your data > Choose what to export > Recipes and photos: **nothing happened**
- Settings > Your data > Choose what to export > Books: **nothing happened**
- Settings > Your data > Choose what to export > Meal plan: **nothing happened**
- Settings > Your data > Choose what to export > Cooking history: **nothing happened**
- Settings > Your data > Choose what to export > Choose what to import: **nothing happened**
- Settings > Your data > Choose what to export > Shopping list (this app's own): **nothing happened**
- Settings > Your data > Choose what to export > Lock exports and backups: **nothing happened**
- Settings > Your data > Choose what to export > Settings: **nothing happened**
- Settings > Your data > Choose what to export > Plenty Connect details: **nothing happened**
- Settings > Your data > Choose what to export > Transfer between devices: **nothing happened**
- Settings > Your data > Choose what to export > Cancel: changed something on the page
- Settings > Your data > Choose what to export > Export: opened a new screen
- Settings > Your data > Choose what to export > Import a file. Mealie, Nextcloud Cookbook, Paprika, Tandoor, a PDF, or a Plenty Recipes backup.: opened another app (com.google.android.documentsui)
- Settings > Your data > Choose what to export > What's stored: changed something on the page
- Settings > Your data > Choose what to import: opened another app (com.google.android.documentsui)
- Settings > Your data > Lock exports and backups: changed something on the page
- Settings > Your data > Transfer between devices: opened a new screen
- Settings > Your data > Transfer between devices > Save to a folder: changed something on the page
- Settings > Your data > Transfer between devices > Share: changed something on the page
- Settings > Your data > Transfer between devices > Send to a device nearby: changed something on the page
- Settings > Your data > Transfer between devices > From a file: changed something on the page
- Settings > Your data > Transfer between devices > Scan another device's code: changed something on the page
- Settings > Your data > Import a file. Mealie, Nextcloud Cookbook, Paprika, Tandoor, a PDF, or a Plenty Recipes backup.: opened another app (com.google.android.documentsui)
- Settings > Your data > What's stored: changed something on the page
- Settings > Backups: opened a new screen
- Settings > Backups > Backup folder, Not chosen: opened another app (com.google.android.documentsui)
- Settings > Backups > How often, Off: changed something on the page
- Settings > Backups > Keep, The newest 7: opened a new screen
- Settings > Backups > Keep, The newest 7 > The newest 2: opened a new screen

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["s1:g_Hu57j9dxDos_QI88lF0zZ4t3EQeNt3oadp0sPL_vnjkRhE9Q", "dev_ZWIyh2rn.", "removed", null], ["s1:HSgKpywVGNg1-NO2k5iHmF3pXMJn2CtYSxls1gcmSLvSyEh8TPI", "dev_NnZuspY6.", "on", null]], "records": {"recipes": {"dev_NnZuspY6.": 1, "dev_ZWIyh2rn.": 1}, "mealplan": {"dev_NnZuspY6.": 1, "dev_ZWIyh2rn.": 1}}}
12 problems
```
