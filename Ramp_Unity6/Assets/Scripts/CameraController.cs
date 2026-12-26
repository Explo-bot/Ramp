using UnityEngine;
using System.Collections;

public class CameraController : MonoBehaviour {

	private const float camDX = 10f;
	private const float camDY = 4f;
	private const float CamSpeed = 60f;

	void LateUpdate()
	{
		// velocità massima indipendente dai fotogrammi al secondo (1 unità a fotogramma a 60 fps)
		float camMax = CamSpeed * Time.deltaTime;
				if (Global.WhoAmI != 0) {
						Camera.main.orthographicSize = Global.orthographicSize;

						// Movimenti Camera
						float cx = Camera.main.transform.position.x;
						float cy = Camera.main.transform.position.y;
						float dx = Global.position.x - cx;
						float dy = Global.position.y - cy;
						float sgn;
						float nvxy;
			
						if (dx < -camDX) {
								nvxy = dx + camDX;
								sgn = Mathf.Sign (nvxy);
								if (Mathf.Abs (nvxy) > camMax)
										nvxy = sgn * camMax;
								cx = cx + nvxy;
						} else if ((dx > camDX)) {
								nvxy = dx - camDX;
								sgn = Mathf.Sign (nvxy);
								if (Mathf.Abs (nvxy) > camMax)
										nvxy = sgn * camMax;				
								cx = cx + nvxy;
						}				
			
						if (dy < -camDY) {
								nvxy = dy + camDY;
								sgn = Mathf.Sign (nvxy);
								if (Mathf.Abs (nvxy) > camMax)
										nvxy = sgn * camMax;
								cy = cy + nvxy;
						} else if (dy > camDY) {
								nvxy = dy - camDY;
								sgn = Mathf.Sign (nvxy);
								if (Mathf.Abs (nvxy) > camMax)
										nvxy = sgn * camMax;
								cy = cy + nvxy;
						}
			
						Camera.main.transform.position = new Vector3 (cx, cy, Camera.main.transform.position.z);
				}
				}
}