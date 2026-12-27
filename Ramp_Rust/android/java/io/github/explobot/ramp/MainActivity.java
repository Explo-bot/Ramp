package io.github.explobot.ramp;

import android.app.Activity;
import android.content.Context;
import android.graphics.Color;
import android.graphics.Point;
import android.hardware.input.InputManager;
import android.net.wifi.WifiManager;
import android.os.Bundle;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.ImageView;
import java.util.HashMap;
import quad_native.QuadNative;

/** La finestra del gioco su Fire TV e Android TV. Il gioco è nella libreria in Rust; qui si traducono telecomando,
 *  controller e tastiera, e si seguono pausa e ritorno. */
public class MainActivity extends Activity implements SurfaceHolder.Callback, View.OnTouchListener, InputManager.InputDeviceListener {
	static { System.loadLibrary("ramp"); }

	// gli stessi numeri di src/controls.rs
	static final int LEFT = 1, RIGHT = 2, UP = 4, DOWN = 8, JUMP = 16, FIRE = 32, SWITCH = 64, START = 128, BACK = 256, OK = 512, CANCEL = 1024;
	/** Tasti e leve premuti in questo momento, tutti i dispositivi insieme. */
	static native void pad(int mask);

	private FrameLayout frame;
	private SurfaceView view;
	private ImageView logo;
	private WifiManager.MulticastLock lock;
	private int height = 720;
	private final HashMap<Long, Integer> keys = new HashMap<>(); // dispositivo e tasto -> comando
	private final HashMap<Integer, Integer> sticks = new HashMap<>(); // dispositivo -> comandi di leve e grilletti

	@Override
	protected void onCreate(Bundle state) {
		super.onCreate(state);
		getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON | WindowManager.LayoutParams.FLAG_FULLSCREEN);
		view = new SurfaceView(this);
		resize();
		view.getHolder().addCallback(this);
		view.setOnTouchListener(this);
		view.setFocusable(true);
		logo = new ImageView(this);
		logo.setImageResource(R.drawable.logo);
		logo.setBackgroundColor(Color.BLACK);
		logo.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
		frame = new FrameLayout(this);
		frame.addView(view);
		frame.addView(logo);
		setContentView(frame);
		view.requestFocus();
		((InputManager) getSystemService(Context.INPUT_SERVICE)).registerInputDeviceListener(this, null);
		try {
			// senza, il Wi-Fi può scartare la domanda di chi cerca una partita
			lock = ((WifiManager) getApplicationContext().getSystemService(Context.WIFI_SERVICE)).createMulticastLock("ramp");
			lock.acquire();
		} catch (RuntimeException e) { lock = null; }
		QuadNative.activityOnCreate(this);
	}
	@Override
	protected void onResume() { super.onResume(); QuadNative.activityOnResume(); }
	@Override
	protected void onPause() { super.onPause(); keys.clear(); sticks.clear(); send(); QuadNative.activityOnPause(); }
	@Override
	protected void onDestroy() {
		super.onDestroy();
		if (lock != null && lock.isHeld()) lock.release();
		android.os.Process.killProcess(android.os.Process.myPid()); // la prossima volta si riparte da zero
	}
	@Override
	public void onWindowFocusChanged(boolean on) {
		super.onWindowFocusChanged(on);
		if (on) getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
			| View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
	}

	// ---- comandi ----

	private static int command(int key) {
		switch (key) {
			case KeyEvent.KEYCODE_DPAD_LEFT: return LEFT;
			case KeyEvent.KEYCODE_DPAD_RIGHT: return RIGHT;
			case KeyEvent.KEYCODE_DPAD_UP: return UP;
			case KeyEvent.KEYCODE_DPAD_DOWN: return DOWN;
			// telecomando
			case KeyEvent.KEYCODE_DPAD_CENTER: return OK;
			case KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE: case KeyEvent.KEYCODE_MEDIA_PLAY: case KeyEvent.KEYCODE_MEDIA_PAUSE: return JUMP;
			case KeyEvent.KEYCODE_MEDIA_FAST_FORWARD: return FIRE;
			case KeyEvent.KEYCODE_MEDIA_REWIND: return SWITCH;
			case KeyEvent.KEYCODE_MENU: return START;
			case KeyEvent.KEYCODE_BACK: case KeyEvent.KEYCODE_ESCAPE: case KeyEvent.KEYCODE_BUTTON_SELECT: return BACK;
			// controller
			case KeyEvent.KEYCODE_BUTTON_A: case KeyEvent.KEYCODE_BUTTON_1: return JUMP;
			case KeyEvent.KEYCODE_BUTTON_B: return CANCEL;
			case KeyEvent.KEYCODE_BUTTON_X: case KeyEvent.KEYCODE_BUTTON_R1: case KeyEvent.KEYCODE_BUTTON_R2: case KeyEvent.KEYCODE_BUTTON_2: return FIRE;
			case KeyEvent.KEYCODE_BUTTON_Y: case KeyEvent.KEYCODE_BUTTON_L1: case KeyEvent.KEYCODE_BUTTON_L2: case KeyEvent.KEYCODE_BUTTON_3: return SWITCH;
			case KeyEvent.KEYCODE_BUTTON_START: return START;
			// tastiera, come sul PC
			case KeyEvent.KEYCODE_SPACE: return JUMP;
			case KeyEvent.KEYCODE_ENTER: case KeyEvent.KEYCODE_NUMPAD_ENTER: return FIRE | START;
			case KeyEvent.KEYCODE_TAB: return SWITCH;
			default: return 0;
		}
	}
	private void send() {
		int m = 0;
		for (int k : keys.values()) m |= k;
		for (int k : sticks.values()) m |= k;
		pad(m);
	}
	@Override
	public boolean dispatchKeyEvent(KeyEvent e) {
		int c = command(e.getKeyCode());
		if (c == 0) return super.dispatchKeyEvent(e); // volume, Home ...
		long id = (long) e.getDeviceId() << 32 | e.getKeyCode();
		if (e.getAction() == KeyEvent.ACTION_DOWN) keys.put(id, c);
		else if (e.getAction() == KeyEvent.ACTION_UP) keys.remove(id);
		send();
		return true;
	}
	@Override
	public boolean dispatchGenericMotionEvent(MotionEvent e) {
		if (!e.isFromSource(InputDevice.SOURCE_JOYSTICK) || e.getActionMasked() != MotionEvent.ACTION_MOVE) return super.dispatchGenericMotionEvent(e);
		float x = e.getAxisValue(MotionEvent.AXIS_X), y = e.getAxisValue(MotionEvent.AXIS_Y);
		float hx = e.getAxisValue(MotionEvent.AXIS_HAT_X), hy = e.getAxisValue(MotionEvent.AXIS_HAT_Y);
		float r = Math.max(e.getAxisValue(MotionEvent.AXIS_RTRIGGER), e.getAxisValue(MotionEvent.AXIS_GAS));
		float l = Math.max(e.getAxisValue(MotionEvent.AXIS_LTRIGGER), e.getAxisValue(MotionEvent.AXIS_BRAKE));
		int m = 0;
		if (x < -0.5f || hx < -0.5f) m |= LEFT;
		if (x > 0.5f || hx > 0.5f) m |= RIGHT;
		if (y < -0.5f || hy < -0.5f) m |= UP;
		if (y > 0.5f || hy > 0.5f) m |= DOWN;
		if (r > 0.5f) m |= FIRE;
		if (l > 0.5f) m |= SWITCH;
		sticks.put(e.getDeviceId(), m);
		send();
		return true; // altrimenti Android rimanderebbe le leve come frecce
	}
	/** Un controller che si spegne a metà di una corsa non deve lasciare John a correre. */
	@Override
	public void onInputDeviceRemoved(int id) {
		sticks.remove(id);
		for (java.util.Iterator<Long> i = keys.keySet().iterator(); i.hasNext(); ) if ((int) (i.next() >> 32) == id) i.remove();
		send();
	}
	@Override
	public void onInputDeviceAdded(int id) {}
	@Override
	public void onInputDeviceChanged(int id) {}

	/** Su telefoni e tavolette compaiono i comandi sullo schermo. */
	@Override
	public boolean onTouch(View v, MotionEvent e) {
		int action = e.getActionMasked();
		float k = (float) height / Math.max(1, v.getHeight());
		for (int i = 0; i < e.getPointerCount(); i++) {
			int phase; // 0 si muove, 1 lascia, 2 tocca, 3 annullato
			switch (action) {
				case MotionEvent.ACTION_MOVE: phase = 0; break;
				case MotionEvent.ACTION_CANCEL: phase = 3; break;
				case MotionEvent.ACTION_DOWN: case MotionEvent.ACTION_POINTER_DOWN: phase = 2; break;
				case MotionEvent.ACTION_UP: case MotionEvent.ACTION_POINTER_UP: phase = 1; break;
				default: return true;
			}
			if (phase != 0 && phase != 3 && i != e.getActionIndex()) continue;
			QuadNative.surfaceOnTouch(e.getPointerId(i), phase, e.getX(i) * k, e.getY(i) * k);
		}
		return true;
	}

	// ---- disegno ----

	/** Il gioco disegna 720 righe, o meno se il televisore è lento; a ingrandire pensa lo schermo. */
	private void resize() {
		Point p = new Point();
		getWindowManager().getDefaultDisplay().getRealSize(p);
		int w = Math.max(p.x, p.y), h = Math.max(1, Math.min(p.x, p.y));
		view.getHolder().setFixedSize(Math.round((float) height * w / h), height);
	}
	@Override
	public void surfaceCreated(SurfaceHolder h) { QuadNative.surfaceOnSurfaceCreated(h.getSurface()); }
	@Override
	public void surfaceDestroyed(SurfaceHolder h) { QuadNative.surfaceOnSurfaceDestroyed(h.getSurface()); }
	@Override
	public void surfaceChanged(SurfaceHolder h, int format, int width, int height) { QuadNative.surfaceOnSurfaceChanged(h.getSurface(), width, height); }

	// ---- chiamati dal gioco ----

	/** Primo fotogramma pronto. */
	public void ready() { runOnUiThread(new Runnable() { @Override public void run() { frame.removeView(logo); } }); }
	public void scale(final int lines) {
		runOnUiThread(new Runnable() { @Override public void run() {
			height = lines;
			// la superficie si rifà da capo: non tutti i televisori si accorgono che ha cambiato misura
			view.setVisibility(View.GONE);
			view.postDelayed(new Runnable() { @Override public void run() { resize(); view.setVisibility(View.VISIBLE); } }, 60);
		} });
	}
	public void leave() { runOnUiThread(new Runnable() { @Override public void run() { finish(); } }); }
	// li cerca la libreria della finestra
	public void setFullScreen(boolean on) {}
	public void showKeyboard(boolean on) {}
	public String getClipboardText() { return ""; }
	public void setClipboardText(String s) {}
}
