void __userpurge sub_4E3020(float *a1@<eax>, float a2, float a3, float a4, int a5, float a6, int a7, float a8)
{
  char v8; // bl
  int v9; // eax
  int v10; // eax
  char v11; // bl
  int v12; // eax
  int v13; // eax
  int v14; // eax
  char v15; // bl
  int v16; // eax
  int v17; // eax
  int v18; // eax
  char v19; // bl
  int v20; // eax
  int v21; // eax
  int v22; // eax
  char v23; // bl
  int v24; // eax
  _BYTE v25[32]; // [esp+4h] [ebp-64h]
  float v26; // [esp+24h] [ebp-44h]
  float v27; // [esp+24h] [ebp-44h]
  float v28; // [esp+28h] [ebp-40h]
  float v29; // [esp+28h] [ebp-40h]
  float v30; // [esp+2Ch] [ebp-3Ch]
  float v31; // [esp+2Ch] [ebp-3Ch]
  float *v32; // [esp+34h] [ebp-34h]
  float v33; // [esp+3Ch] [ebp-2Ch]
  float v34; // [esp+40h] [ebp-28h]
  float v35; // [esp+44h] [ebp-24h]
  int *v36; // [esp+48h] [ebp-20h]
  int *v37; // [esp+4Ch] [ebp-1Ch]
  int *v38; // [esp+50h] [ebp-18h]
  int *v39; // [esp+54h] [ebp-14h]
  float v40; // [esp+58h] [ebp-10h]
  float v41; // [esp+5Ch] [ebp-Ch]
  float v42; // [esp+60h] [ebp-8h]
  float v43; // [esp+64h] [ebp-4h]
  float v44; // [esp+98h] [ebp+30h]

  if ( a6 > 0.0 )
  {
    v26 = a2 * a1[17] + a3 * a1[20] + a4 * a1[23];
    v28 = a2 * a1[18] + a3 * a1[21] + a4 * a1[24];
    v30 = a2 * a1[19] + a3 * a1[22] + a4 * a1[25];
    v27 = v26 + a1[14];
    v29 = v28 + a1[15];
    v31 = v30 + a1[16];
    if ( SLODWORD(v31) <= 1133903872 && SLODWORD(v31) > 1065353216 )
    {
      if ( fabs(v31) == 0.0 )
        v31 = 0.000015259022;
      v33 = 1.0 / v31;
      *(float *)v25 = flt_5B0950 * v33 * v27 + flt_680F98;
      *(float *)&v25[4] = flt_5B0954 * v33 * v29 + flt_680F9C;
      if ( (a7 & 0x7FFFFFFF) == 0 )
        *(float *)&a7 = v31;
      v44 = *(float *)&a7 + a8;
      *(float *)&v25[8] = v44;
      *(float *)&v25[12] = 1.0 / v44;
      if ( *(int *)&v25[12] < 0 || *(int *)&v25[12] >= dword_680F94 )
      {
        v8 = 16;
      }
      else
      {
        v8 = 0;
        if ( *(int *)&v25[4] < 0 || *(int *)&v25[4] < dword_680F80 )
        {
          v8 = 8;
        }
        else if ( *(int *)&v25[4] > dword_680F84 )
        {
          v8 = 4;
        }
        if ( *(int *)v25 < 0 || *(int *)v25 < dword_680F78 )
        {
          v8 |= 1u;
        }
        else if ( *(int *)v25 > dword_680F7C )
        {
          v8 |= 2u;
        }
      }
      v25[20] = v8;
      if ( v8 == 0 )
      {
        *(_DWORD *)&v25[16] = a5;
        v32 = (float *)dword_828FD8;
        dword_828FD8 += 223;
        LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
        if ( dword_828FD8 - dword_828FD0 <= dword_828FD4 )
        {
          v34 = flt_5B0950 * v33 * a6;
          v35 = flt_5B0954 * v33 * a6;
          v36 = (int *)(v32 + 16);
          v37 = (int *)(v32 + 24);
          v38 = (int *)(v32 + 32);
          v39 = (int *)(v32 + 40);
          v40 = 1.0 / v31;
          v43 = (v29 * v40 + v27 * v40) * flt_599FEF * flt_599FF3;
          *((_WORD *)v32 + 2) = 0;
          *v32 = 0.0;
          *((_WORD *)v32 + 3) = 129;
          *((_DWORD *)v32 + 6) = &unk_8AA3C4;
          *((_DWORD *)v32 + 2) = v32 + 16;
          *((_DWORD *)v32 + 3) = v32 + 24;
          *((_DWORD *)v32 + 4) = v32 + 32;
          *((_DWORD *)v32 + 5) = v32 + 40;
          v32[7] = *(float *)&v25[8];
          qmemcpy(v32 + 40, v25, 32);
          qmemcpy(v32 + 32, v32 + 40, 0x20u);
          qmemcpy(v32 + 24, v32 + 32, 0x20u);
          qmemcpy(v32 + 16, v32 + 24, 0x20u);
          sub_5471C0(v43);
          v41 = v43 * v34;
          sub_5471E0(v43);
          v42 = v43 * v35;
          v32[16] = v32[16] - v41;
          v32[17] = v32[17] + v42;
          v32[24] = v32[24] + v42;
          v32[25] = v32[25] + v41;
          v32[32] = v32[32] + v41;
          v32[33] = v32[33] - v42;
          v32[40] = v32[40] - v42;
          v32[41] = v32[41] - v41;
          v9 = *((_DWORD *)v32 + 19);
          if ( v9 < 0 || v9 >= dword_680F94 )
          {
            v11 = 16;
          }
          else
          {
            v10 = *((_DWORD *)v32 + 17);
            v11 = 0;
            if ( v10 < 0 || v10 < dword_680F80 )
            {
              v11 = 8;
            }
            else if ( v10 > dword_680F84 )
            {
              v11 = 4;
            }
            v12 = *v36;
            if ( *v36 < 0 || v12 < dword_680F78 )
            {
              v11 |= 1u;
            }
            else if ( v12 > dword_680F7C )
            {
              v11 |= 2u;
            }
          }
          *((_BYTE *)v32 + 84) = v11;
          v13 = *((_DWORD *)v32 + 27);
          if ( v13 < 0 || v13 >= dword_680F94 )
          {
            v15 = 16;
          }
          else
          {
            v14 = *((_DWORD *)v32 + 25);
            v15 = 0;
            if ( v14 < 0 || v14 < dword_680F80 )
            {
              v15 = 8;
            }
            else if ( v14 > dword_680F84 )
            {
              v15 = 4;
            }
            v16 = *v37;
            if ( *v37 < 0 || v16 < dword_680F78 )
            {
              v15 |= 1u;
            }
            else if ( v16 > dword_680F7C )
            {
              v15 |= 2u;
            }
          }
          *((_BYTE *)v32 + 116) = v15;
          v17 = *((_DWORD *)v32 + 35);
          if ( v17 < 0 || v17 >= dword_680F94 )
          {
            v19 = 16;
          }
          else
          {
            v18 = *((_DWORD *)v32 + 33);
            v19 = 0;
            if ( v18 < 0 || v18 < dword_680F80 )
            {
              v19 = 8;
            }
            else if ( v18 > dword_680F84 )
            {
              v19 = 4;
            }
            v20 = *v38;
            if ( *v38 < 0 || v20 < dword_680F78 )
            {
              v19 |= 1u;
            }
            else if ( v20 > dword_680F7C )
            {
              v19 |= 2u;
            }
          }
          *((_BYTE *)v32 + 148) = v19;
          v21 = *((_DWORD *)v32 + 43);
          if ( v21 < 0 || v21 >= dword_680F94 )
          {
            v23 = 16;
          }
          else
          {
            v22 = *((_DWORD *)v32 + 41);
            v23 = 0;
            if ( v22 < 0 || v22 < dword_680F80 )
            {
              v23 = 8;
            }
            else if ( v22 > dword_680F84 )
            {
              v23 = 4;
            }
            v24 = *v39;
            if ( *v39 < 0 || v24 < dword_680F78 )
            {
              v23 |= 1u;
            }
            else if ( v24 > dword_680F7C )
            {
              v23 |= 2u;
            }
          }
          *((_BYTE *)v32 + 180) = v23;
        }
        else
        {
          sub_4010E0(aRenderGettmRam_2);
        }
        sub_523340(flt_86FA9C);
      }
    }
  }
}
