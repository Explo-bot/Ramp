using UnityEngine;

public static class BodyExtensions
{
	public static bool IsKinematic(this Rigidbody2D body)
	{
		return body.bodyType == RigidbodyType2D.Kinematic;
	}

	public static void SetKinematic(this Rigidbody2D body, bool kinematic)
	{
		RigidbodyType2D type = kinematic ? RigidbodyType2D.Kinematic : RigidbodyType2D.Dynamic;
		if (body.bodyType != type) body.bodyType = type;
	}
}
