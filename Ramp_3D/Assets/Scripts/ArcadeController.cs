using UnityEngine;
using System.Collections;

public class ArcadeController : MonoBehaviour {

	public GameObject Label;

	private bool ok = false;
	private AudioSource music;
	private float opac = 0;
	// Use this for initialization
	void Start () {
	
		music = GetComponent<AudioSource> ();
	}
	
	// Update is called once per frame
	void FixedUpdate () {
		if (ok) {
					if (GameInput.Down && (music.volume > 0)) {
							music.volume -= .004f;
					}
					if (GameInput.Up && (music.volume < 1)) {
							music.volume += .004f;
					}
					if(opac<1f)opac+=.04f;

				} else 
				{
					if(opac>0f)opac-=.04f;
			
				}
	}
	void Update () {
				Label.GetComponent<Renderer>().material.color = new Color (1f, 1f, 1f, opac);
		}

	void OnTriggerEnter2D(Collider2D coll)
	{
		ok = true;
	}
	void OnTriggerExit2D(Collider2D coll)
	{
		ok = false;
	}

	public void Play(bool m)
	{
		music.mute = !m;
		if (m) 
			music.Play ();
		else
			music.Stop ();
	}
}
