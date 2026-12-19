package io.github.benbb96.cairnnotes

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  companion object {
    const val ACTION_CAPTURE = "io.github.benbb96.cairnnotes.CAPTURE"
  }

  @Volatile private var captureRequested = false

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    captureRequested = intent?.action == ACTION_CAPTURE
    super.onCreate(savedInstanceState)
    askForAllFilesAccess()
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    if (intent.action == ACTION_CAPTURE) captureRequested = true
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Bridge(webView), "CairnNotesAndroid")
  }

  /** What the page asks of Android: whether the tile opened it, and the keyboard. */
  inner class Bridge(private val webView: WebView) {
    @JavascriptInterface
    fun takeCapture(): Boolean {
      val requested = captureRequested
      captureRequested = false
      return requested
    }

    @JavascriptInterface
    fun showKeyboard() {
      webView.post {
        webView.requestFocus()
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
        imm.showSoftInput(webView, InputMethodManager.SHOW_IMPLICIT)
      }
    }
  }

  private fun askForAllFilesAccess() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R || Environment.isExternalStorageManager()) return
    val intent = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:$packageName"))
    startActivity(intent)
  }
}
