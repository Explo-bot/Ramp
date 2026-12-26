// Materiale unico dei modelli 3D: colore nei vertici (alfa = lucentezza), luce a fasce morbide, ombre e foschia lontana.
Shader "Ramp/Toon"
{
	Properties
	{
		_BaseMap ("Texture", 2D) = "white" {}
		_Tint ("Tinta", Color) = (1,1,1,1)
		_Glow ("Luce propria", Range(0,1)) = 0
		_Haze ("Foschia", Range(0,1)) = 1
		_Alpha ("Opacità", Range(0,1)) = 1
		[Enum(UnityEngine.Rendering.CullMode)] _Cull ("Facce nascoste", Float) = 2
	}
	SubShader
	{
		Tags { "RenderPipeline"="UniversalPipeline" "RenderType"="Opaque" "Queue"="Geometry" }
		Cull [_Cull]

		HLSLINCLUDE
		#include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"
		TEXTURE2D(_BaseMap); SAMPLER(sampler_BaseMap);
		CBUFFER_START(UnityPerMaterial)
			float4 _BaseMap_ST;
			half4 _Tint;
			half _Glow;
			half _Haze;
			half _Alpha;
			float _Cull;
		CBUFFER_END
		ENDHLSL

		Pass
		{
			Name "Forward"
			Tags { "LightMode"="UniversalForward" }
			HLSLPROGRAM
			#pragma vertex vert
			#pragma fragment frag
			#pragma multi_compile _ _MAIN_LIGHT_SHADOWS
			#pragma multi_compile_fragment _ _SHADOWS_SOFT
			#pragma multi_compile_local_fragment _ _DITHER
			#include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Lighting.hlsl"

			struct A { float4 pos : POSITION; float3 n : NORMAL; half4 c : COLOR; float2 uv : TEXCOORD0; };
			struct V { float4 pos : SV_POSITION; float3 ws : TEXCOORD0; half3 n : TEXCOORD1; float2 uv : TEXCOORD2; half4 c : COLOR; };

			V vert (A i)
			{
				V o;
				o.ws = TransformObjectToWorld(i.pos.xyz);
				o.pos = TransformWorldToHClip(o.ws);
				o.n = TransformObjectToWorldNormal(i.n);
				o.uv = TRANSFORM_TEX(i.uv, _BaseMap);
				o.c = i.c;
				#ifndef UNITY_COLORSPACE_GAMMA
				o.c.rgb = SRGBToLinear(o.c.rgb);
				#endif
				return o;
			}

			half4 frag (V i) : SV_Target
			{
				#ifdef _DITHER // trasparenza a retino: niente ordinamento, costa poco anche sul telefono
				uint2 q = uint2(i.pos.xy) % 4;
				uint b = ((q.x ^ q.y) & 1) << 3 | (q.y & 1) << 2 | (((q.x ^ q.y) >> 1) & 1) << 1 | ((q.y >> 1) & 1);
				clip(_Alpha - (b + 0.5) / 16);
				#endif
				half3 albedo = i.c.rgb * SAMPLE_TEXTURE2D(_BaseMap, sampler_BaseMap, i.uv).rgb * _Tint.rgb;
				half3 n = normalize(i.n);
				half3 v = normalize(GetCameraPositionWS() - i.ws);
				Light l = GetMainLight(TransformWorldToShadowCoord(i.ws));
				// le ombre cadono solo sulla zona di gioco, non sulle colline
				half shade = lerp(l.shadowAttenuation, 1, saturate((i.ws.z - 12) / 8));
				half lit = smoothstep(0.38, 0.66, dot(n, l.direction) * 0.5 + 0.5) * lerp(0.1, 1, shade);
				half3 ambient = lerp(half3(0.50, 0.44, 0.50), half3(0.50, 0.55, 0.66), n.y * 0.5 + 0.5);
				half3 col = albedo * (ambient + lit * l.color * 0.5);
				half gloss = 1 - i.c.a;
				col += gloss * pow(saturate(dot(n, normalize(l.direction + v))), 60) * shade;
				col += albedo * pow(1 - saturate(dot(n, v)), 3) * 0.35;
				col = lerp(col, albedo, _Glow);
				half haze = saturate((i.ws.z - 25) / 330) * _Haze;
				#ifdef UNITY_COLORSPACE_GAMMA
				col = lerp(col, half3(0.80, 0.90, 0.99), haze);
				#else
				col = lerp(col, half3(0.604, 0.787, 0.98), haze);
				#endif
				return half4(col, 1);
			}
			ENDHLSL
		}

		Pass
		{
			Name "ShadowCaster"
			Tags { "LightMode"="ShadowCaster" }
			ColorMask 0
			HLSLPROGRAM
			#pragma vertex vert
			#pragma fragment frag
			#include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Shadows.hlsl"
			float3 _LightDirection;
			float4 vert (float4 pos : POSITION, float3 n : NORMAL) : SV_POSITION
			{
				float4 p = TransformWorldToHClip(ApplyShadowBias(TransformObjectToWorld(pos.xyz), TransformObjectToWorldNormal(n), _LightDirection));
				#if UNITY_REVERSED_Z
				p.z = min(p.z, UNITY_NEAR_CLIP_VALUE);
				#else
				p.z = max(p.z, UNITY_NEAR_CLIP_VALUE);
				#endif
				return p;
			}
			half4 frag () : SV_Target { return 0; }
			ENDHLSL
		}

		Pass
		{
			Name "DepthOnly"
			Tags { "LightMode"="DepthOnly" }
			ColorMask R
			HLSLPROGRAM
			#pragma vertex vert
			#pragma fragment frag
			float4 vert (float4 pos : POSITION) : SV_POSITION { return TransformObjectToHClip(pos.xyz); }
			half4 frag () : SV_Target { return 0; }
			ENDHLSL
		}
	}
}
