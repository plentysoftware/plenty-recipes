# build: failure

- commit: 8fd7fe2de9818690a877e02444133b262991cb05
- ref: dev
- run: https://github.com/d-plenty/plenty-recipes/actions/runs/47111135324
- time: 2026-12-03T13:03:36Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:checkFossDebugDuplicateClasses' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.internal.tasks.CheckDuplicatesRunnable
   > Duplicate class android.support.v4.app.INotificationSideChannel found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.app.INotificationSideChannel$Stub found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.app.INotificationSideChannel$Stub$Proxy found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
```
## End of the log
```
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/extensions/String.kt:123:37 'enum entry WEBP: Bitmap.CompressFormat' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/extensions/String.kt:336:55 Redundant call of conversion method.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/extensions/TabLayout.kt:8:5 'fun setOnTabSelectedListener(p0: TabLayout.OnTabSelectedListener?): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/extensions/View.kt:55:29 'static field FLAG_IGNORE_GLOBAL_SETTING: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/extensions/View.kt:68:19 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/extensions/View.kt:70:19 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/Constants.kt:665:48 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/Constants.kt:699:62 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/Constants.kt:699:65 'static field PROTOCOL_SKYPE: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:407:29 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:408:29 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:408:32 'static field PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:409:29 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:409:32 'static field CUSTOM_PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:413:69 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:413:72 'static field CONTENT_ITEM_TYPE: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:417:60 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:418:59 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:418:62 'static field PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:419:63 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:419:66 'static field CUSTOM_PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1040:84 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1040:87 'static field CONTENT_ITEM_TYPE: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1049:62 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1049:65 'static field CONTENT_ITEM_TYPE: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1050:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1051:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1051:50 'static field PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1052:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1052:50 'static field CUSTOM_PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1182:50 'static fun getBitmap(p0: ContentResolver!, p1: Uri!): Bitmap!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1342:62 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1342:65 'static field CONTENT_ITEM_TYPE: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1343:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1344:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1344:50 'static field PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1345:47 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/ContactsHelper.kt:1345:50 'static field CUSTOM_PROTOCOL: String' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/Converters.kt:41:34 Condition is always 'false'.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/LocalContactsHelper.kt:21:97 Unchecked cast of 'MutableList<Contact?>' to 'ArrayList<Contact>'.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/LocalContactsHelper.kt:78:46 'static fun getBitmap(p0: ContentResolver!, p1: Uri!): Bitmap!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/LocalContactsHelper.kt:150:67 Unchecked cast of 'MutableList<Long?>' to 'ArrayList<Long>'.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/MyContextWrapper.kt:25:26 'constructor(p0: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/MyContextWrapper.kt:38:71 'field locale: Locale!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/MyContextWrapper.kt:44:16 'field locale: Locale!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/SimpleContactsHelper.kt:333:38 'fun getDrawable(p0: Int): Drawable!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/SimpleContactsHelper.kt:385:22 'fun into(p0: Int, p1: Int): FutureTarget<Bitmap!>!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:141:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:141:28 'static field PROTOCOL_AIM: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:142:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:142:28 'static field PROTOCOL_YAHOO: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:143:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:143:28 'static field PROTOCOL_MSN: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:144:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:144:28 'static field PROTOCOL_ICQ: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:145:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:145:28 'static field PROTOCOL_SKYPE: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:146:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:146:28 'static field PROTOCOL_GOOGLE_TALK: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:147:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:147:28 'static field PROTOCOL_QQ: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:148:25 'class Im : Any, ContactsContract.CommonDataKinds.CommonColumns, ContactsContract.DataColumnsWithJoins' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:148:28 'static field PROTOCOL_JABBER: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/helpers/VcfExporter.kt:171:66 'static fun getBitmap(p0: ContentResolver!, p1: Uri!): Bitmap!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/interfaces/ItemMoveCallback.kt:23:40 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/interfaces/ItemMoveCallback.kt:23:64 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/SimpleContact.kt:68:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/SimpleContact.kt:88:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/contacts/Contact.kt:242:34 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/models/contacts/Contact.kt:261:38 'static fun compare(p0: String!, p1: String!): Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/FingerprintTab.kt:22:35 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/MyRecyclerView.kt:20:37 'constructor(): Handler' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/MyRecyclerView.kt:232:23 'val adapterPosition: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/RenamePatternTab.kt:135:24 Java type mismatch: inferred type is 'Date?', but 'Date' was expected.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuItemPopup.kt:124:50 'val width: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:35 'val defaultDisplay: Display!' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-recipes/plenty-recipes/plenty-apps/commons/src/main/kotlin/org/fossify/commons/views/bottomactionmenu/BottomActionMenuView.kt:144:50 'val width: Int' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileDebugJavaWithJavac
> Task :plenty-apps:commons:compressDebugJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToDirDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1796302855426.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-recipes/plenty-recipes/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:checkFossDebugDuplicateClasses' (registered by plugin 'com.android.internal.application').
> A failure occurred while executing com.android.build.gradle.internal.tasks.CheckDuplicatesRunnable
   > Duplicate class android.support.v4.app.INotificationSideChannel found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.app.INotificationSideChannel$Stub found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.app.INotificationSideChannel$Stub$Proxy found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.os.IResultReceiver found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.os.IResultReceiver$Stub found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.os.IResultReceiver$Stub$Proxy found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.os.ResultReceiver found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.os.ResultReceiver$1 found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.os.ResultReceiver$MyResultReceiver found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     Duplicate class android.support.v4.os.ResultReceiver$MyRunnable found in modules core-1.18.0.aar -> core-1.18.0-runtime (androidx.core:core:1.18.0) and support-compat-25.3.0.aar -> support-compat-25.3.0-runtime (com.android.support:support-compat:25.3.0)
     
     Learn how to fix dependency resolution errors at https://d.android.com/r/tools/classpath-sync-errors

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 2m 47s
37 actionable tasks: 37 executed
```
