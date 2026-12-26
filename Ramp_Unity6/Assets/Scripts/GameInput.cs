using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.Controls;

// Comandi del gioco, letti con l'Input System: tastiera, gamepad, joystick e schermo touch.
//
// Gamepad: levetta sinistra o croce, A salta, X spara, Y cambia arma (anche i grilletti destro e sinistro).
// Joystick semplici: leva, pulsante 1 salta, 2 spara, 3 cambia arma.
public static class GameInput
{
	const float StickThreshold = 0.5f;

	public static bool Left   { get { return Held(Key.LeftArrow)  || Stick(-1, 0) || TouchControls.Held(TouchButton.Left); } }
	public static bool Right  { get { return Held(Key.RightArrow) || Stick(1, 0)  || TouchControls.Held(TouchButton.Right); } }
	public static bool Up     { get { return Held(Key.UpArrow)    || Stick(0, 1)  || TouchControls.Held(TouchButton.Up); } }
	public static bool Down   { get { return Held(Key.DownArrow)  || Stick(0, -1) || TouchControls.Held(TouchButton.Down); } }

	public static bool Jump
	{
		get
		{
			if (Held(Key.Space) || TouchControls.Held(TouchButton.Jump)) return true;
			foreach (Gamepad g in Gamepad.all) if (g.buttonSouth.isPressed) return true;
			foreach (Joystick j in Joystick.all) if (JoystickButton(j, 1).isPressed) return true;
			return false;
		}
	}

	public static bool FirePressed
	{
		get
		{
			if (Pressed(Key.Enter) || TouchControls.Pressed(TouchButton.Fire)) return true;
			foreach (Gamepad g in Gamepad.all) if (g.buttonWest.wasPressedThisFrame || g.rightTrigger.wasPressedThisFrame) return true;
			return JoystickPressed(2);
		}
	}

	public static bool SwitchPressed
	{
		get
		{
			if (Pressed(Key.Tab) || TouchControls.Pressed(TouchButton.Switch)) return true;
			foreach (Gamepad g in Gamepad.all) if (g.buttonNorth.wasPressedThisFrame || g.leftTrigger.wasPressedThisFrame) return true;
			return JoystickPressed(3);
		}
	}

	// Un gamepad o un joystick viene usato in questo momento (serve al menu).
	public static bool PadUsed
	{
		get
		{
			if (Stick(-1, 0) || Stick(1, 0) || Stick(0, 1) || Stick(0, -1) || JoystickPressed(1)) return true;
			foreach (Gamepad g in Gamepad.all) if (g.buttonSouth.wasPressedThisFrame || g.startButton.wasPressedThisFrame) return true;
			return false;
		}
	}

	public static bool Held(Key key)
	{
		return Keyboard.current != null && Keyboard.current[key].isPressed;
	}

	public static bool Pressed(Key key)
	{
		return Keyboard.current != null && Keyboard.current[key].wasPressedThisFrame;
	}

	// Leva o croce spinta nella direzione indicata. In diagonale valgono entrambe le direzioni.
	static bool Stick(int x, int y)
	{
		foreach (Gamepad g in Gamepad.all)
			if (Toward(g.leftStick, x, y) || Toward(g.dpad, x, y)) return true;
		foreach (Joystick j in Joystick.all)
			if (Toward(j.stick, x, y) || Toward(j.hatswitch, x, y)) return true;
		return false;
	}

	static bool Toward(Vector2Control c, int x, int y)
	{
		return c != null && Vector2.Dot(c.ReadValue(), new Vector2(x, y)) > StickThreshold;
	}

	public static bool JoystickPressed(int button)
	{
		foreach (Joystick j in Joystick.all)
		{
			ButtonControl b = JoystickButton(j, button);
			if (b != null && b.wasPressedThisFrame) return true;
		}
		return false;
	}

	// Il pulsante 1 è sempre il "grilletto"; gli altri possono mancare.
	static ButtonControl JoystickButton(Joystick j, int button)
	{
		return button == 1 ? j.trigger : j.TryGetChildControl<ButtonControl>("button" + button);
	}

	// Cifra da 1 a 9 premuta in questo frame, 0 se nessuna.
	public static int DigitPressed()
	{
		for (int n = 1; n <= 9; n++)
			if (Pressed(Key.Digit1 + (n - 1)) || Pressed(Key.Numpad1 + (n - 1)))
				return n;
		return 0;
	}
}
