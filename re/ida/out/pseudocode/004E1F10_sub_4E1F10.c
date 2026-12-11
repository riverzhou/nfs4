float *__userpurge sub_4E1F10@<eax>(float *result@<eax>, int a2, int a3, int a4, int a5)
{
  char v5; // bl
  __int16 v6; // cx
  int v7; // eax
  int v8; // eax
  char v9; // bl
  int v10; // eax
  int v11; // eax
  int v12; // eax
  char v13; // bl
  int v14; // eax
  int v15; // eax
  int v16; // eax
  char v17; // bl
  int v18; // eax
  int v19; // eax
  int v20; // eax
  char v21; // bl
  int v22; // eax
  int v23; // eax
  int v24; // eax
  char v25; // bl
  int v26; // eax
  int v27; // eax
  int v28; // eax
  char v29; // bl
  int v30; // eax
  int v31; // eax
  int v32; // eax
  char v33; // bl
  int v34; // eax
  int v35; // eax
  int v36; // eax
  char v37; // bl
  int v38; // eax
  _BYTE v39[32]; // [esp+4h] [ebp-3Ah]
  float v40; // [esp+24h] [ebp-1Ah]
  float v41; // [esp+28h] [ebp-16h]
  float v42; // [esp+2Ch] [ebp-12h]
  float v43; // [esp+30h] [ebp-Eh]
  float v44; // [esp+30h] [ebp-Eh]
  float v45; // [esp+34h] [ebp-Ah]
  float v46; // [esp+34h] [ebp-Ah]
  float v47; // [esp+38h] [ebp-6h]
  float v48; // [esp+38h] [ebp-6h]
  float *v49; // [esp+44h] [ebp+6h]
  float *v50; // [esp+48h] [ebp+Ah]
  float v51; // [esp+4Ch] [ebp+Eh]
  float v52; // [esp+50h] [ebp+12h]
  float v53; // [esp+54h] [ebp+16h]
  int v54; // [esp+58h] [ebp+1Ah]
  int *v55; // [esp+5Ch] [ebp+1Eh]
  int *v56; // [esp+60h] [ebp+22h]
  int *v57; // [esp+64h] [ebp+26h]
  float v58; // [esp+68h] [ebp+2Ah]
  float v59; // [esp+6Ch] [ebp+2Eh]
  float v60; // [esp+70h] [ebp+32h]
  float v61; // [esp+74h] [ebp+36h]
  float *v62; // [esp+78h] [ebp+3Ah]
  float v63; // [esp+7Ch] [ebp+3Eh]
  float v64; // [esp+80h] [ebp+42h]
  int *v65; // [esp+84h] [ebp+46h]
  int *v66; // [esp+88h] [ebp+4Ah]
  int *v67; // [esp+8Ch] [ebp+4Eh]
  int *v68; // [esp+90h] [ebp+52h]
  float v69; // [esp+94h] [ebp+56h]
  float v70; // [esp+98h] [ebp+5Ah]
  float v71; // [esp+9Ch] [ebp+5Eh]
  float v72; // [esp+A0h] [ebp+62h]
  float v73; // [esp+A4h] [ebp+66h]
  int *v74; // [esp+A8h] [ebp+6Ah]
  float *v75; // [esp+ACh] [ebp+6Eh]

  v62 = result;
  if ( dword_7C3D44 != 2 )
  {
    *(float *)&result = COERCE_FLOAT(sub_4E1DB0());
    v75 = result;
    if ( *(float *)&result != 0.0 )
    {
      v52 = flt_81ACFC[6 * a5];
      v40 = (double)a2 * flt_599FB3;
      v41 = (double)a3 * flt_599FB3;
      v42 = flt_599FB3 * (double)a4;
      v43 = v40 * v62[17] + v41 * v62[20] + v42 * v62[23];
      v45 = v40 * v62[18] + v41 * v62[21] + v42 * v62[24];
      v47 = v40 * v62[19] + v41 * v62[22] + v42 * v62[25];
      v44 = v43 + v62[14];
      v46 = v45 + v62[15];
      result = v62;
      v48 = v47 + v62[16];
      if ( SLODWORD(v48) <= 1132462080 && SLODWORD(v48) >= 1065353216 )
      {
        if ( fabs(v48) == 0.0 )
          v48 = 0.000015259022;
        v51 = 1.0 / v48;
        *(float *)v39 = flt_5B0950 * v51 * v44 + flt_680F98;
        *(float *)&v39[8] = v48;
        *(float *)&v39[4] = flt_5B0954 * v51 * v46 + flt_680F9C;
        *(float *)&v39[12] = v51 * dbl_599FB7;
        result = *(float **)&v39[12];
        if ( *(int *)&v39[12] < 0 || *(int *)&v39[12] >= dword_680F94 )
        {
          v5 = 16;
        }
        else
        {
          v5 = 0;
          if ( *(int *)&v39[4] < 0 || *(int *)&v39[4] < dword_680F80 )
          {
            v5 = 8;
          }
          else if ( *(int *)&v39[4] > dword_680F84 )
          {
            v5 = 4;
          }
          *(float *)&result = flt_5B0950 * v51 * v44 + flt_680F98;
          if ( *(int *)v39 < 0 || *(int *)v39 < dword_680F78 )
          {
            v5 |= 1u;
          }
          else if ( *(int *)v39 > dword_680F7C )
          {
            v5 |= 2u;
          }
        }
        v39[20] = v5;
        BYTE1(result) = v5;
        if ( v5 == 0 )
        {
          v54 = 256 - (int)v48;
          v6 = (_WORD)v54 << 8;
          if ( v54 << 8 >= 0x10000 )
            HIBYTE(v6) = -1;
          v49 = (float *)dword_828FD8;
          dword_828FD8 += 223;
          LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
          if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
            goto LABEL_24;
          v53 = flt_5B0950 * dbl_599FBF * v52;
          v73 = dbl_599FBF * flt_5B0954 * v52;
          v74 = (int *)(v49 + 16);
          v55 = (int *)(v49 + 24);
          v56 = (int *)(v49 + 32);
          v57 = (int *)(v49 + 40);
          v58 = 1.0 / v48;
          v61 = -(v46 * v58 + v44 * v58) * flt_599FC7 * flt_599FCB;
          *((_WORD *)v49 + 2) = 0;
          *v49 = 0.0;
          *((_WORD *)v49 + 3) = 129;
          *((_DWORD *)v49 + 6) = &unk_8AA3A0;
          *((_DWORD *)v49 + 2) = v49 + 16;
          *((_DWORD *)v49 + 3) = v49 + 24;
          *((_DWORD *)v49 + 4) = v49 + 32;
          *((_DWORD *)v49 + 5) = v49 + 40;
          v49[7] = v48;
          *(_DWORD *)&v39[16] = ((HIBYTE(v6) * ((unsigned int)v75 & 0xFF00FF)) >> 8) & 0xFF00FF
                              | (HIBYTE(v6) * (((unsigned int)v75 & 0xFF00FF00) >> 8)) & 0xFF00FF00;
          qmemcpy(v49 + 40, v39, 32);
          qmemcpy(v49 + 32, v49 + 40, 0x20u);
          qmemcpy(v49 + 24, v49 + 32, 0x20u);
          qmemcpy(v49 + 16, v49 + 24, 0x20u);
          sub_5471C0(v61);
          v59 = v61 * v53;
          sub_5471E0(v61);
          v60 = v61 * v73;
          v49[16] = v49[16] - v59;
          v49[17] = v49[17] + v60;
          v49[24] = v49[24] + v60;
          v49[25] = v49[25] + v59;
          v49[32] = v49[32] + v59;
          v49[33] = v49[33] - v60;
          v49[40] = v49[40] - v60;
          v49[41] = v49[41] - v59;
          v7 = *((_DWORD *)v49 + 19);
          if ( v7 < 0 || v7 >= dword_680F94 )
          {
            v9 = 16;
          }
          else
          {
            v8 = *((_DWORD *)v49 + 17);
            v9 = 0;
            if ( v8 < 0 || v8 < dword_680F80 )
            {
              v9 = 8;
            }
            else if ( v8 > dword_680F84 )
            {
              v9 = 4;
            }
            v10 = *v74;
            if ( *v74 < 0 || v10 < dword_680F78 )
            {
              v9 |= 1u;
            }
            else if ( v10 > dword_680F7C )
            {
              v9 |= 2u;
            }
          }
          *((_BYTE *)v49 + 84) = v9;
          v11 = *((_DWORD *)v49 + 27);
          if ( v11 < 0 || v11 >= dword_680F94 )
          {
            v13 = 16;
          }
          else
          {
            v12 = *((_DWORD *)v49 + 25);
            v13 = 0;
            if ( v12 < 0 || v12 < dword_680F80 )
            {
              v13 = 8;
            }
            else if ( v12 > dword_680F84 )
            {
              v13 = 4;
            }
            v14 = *v55;
            if ( *v55 < 0 || v14 < dword_680F78 )
            {
              v13 |= 1u;
            }
            else if ( v14 > dword_680F7C )
            {
              v13 |= 2u;
            }
          }
          *((_BYTE *)v49 + 116) = v13;
          v15 = *((_DWORD *)v49 + 35);
          if ( v15 < 0 || v15 >= dword_680F94 )
          {
            v17 = 16;
          }
          else
          {
            v16 = *((_DWORD *)v49 + 33);
            v17 = 0;
            if ( v16 < 0 || v16 < dword_680F80 )
            {
              v17 = 8;
            }
            else if ( v16 > dword_680F84 )
            {
              v17 = 4;
            }
            v18 = *v56;
            if ( *v56 < 0 || v18 < dword_680F78 )
            {
              v17 |= 1u;
            }
            else if ( v18 > dword_680F7C )
            {
              v17 |= 2u;
            }
          }
          *((_BYTE *)v49 + 148) = v17;
          v19 = *((_DWORD *)v49 + 43);
          if ( v19 < 0 || v19 >= dword_680F94 )
          {
            v21 = 16;
          }
          else
          {
            v20 = *((_DWORD *)v49 + 41);
            v21 = 0;
            if ( v20 < 0 || v20 < dword_680F80 )
            {
              v21 = 8;
            }
            else if ( v20 > dword_680F84 )
            {
              v21 = 4;
            }
            v22 = *v57;
            if ( *v57 < 0 || v22 < dword_680F78 )
            {
              v21 |= 1u;
            }
            else if ( v22 > dword_680F7C )
            {
              v21 |= 2u;
            }
          }
          *((_BYTE *)v49 + 180) = v21;
          *(_DWORD *)&v39[16] = v75;
          v50 = (float *)dword_828FD8;
          dword_828FD8 += 223;
          LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
          if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
          {
LABEL_24:
            *(float *)&result = COERCE_FLOAT(sub_4010E0(aRenderGettmRam_2));
          }
          else
          {
            v63 = flt_5B0950 * *(float *)&v39[12] * v52 * dbl_599FCF;
            v64 = dbl_599FCF * (flt_5B0954 * *(float *)&v39[12] * v52);
            v65 = (int *)(v50 + 16);
            v66 = (int *)(v50 + 24);
            v67 = (int *)(v50 + 32);
            v68 = (int *)(v50 + 40);
            v69 = 1.0 / v48;
            v72 = (v46 * v69 + v44 * v69) * flt_599FC7 * flt_599FCB;
            *((_WORD *)v50 + 2) = 0;
            *(_DWORD *)v50 = v49;
            *((_WORD *)v50 + 3) = 129;
            *((_DWORD *)v50 + 6) = &unk_8AA3C4;
            *((_DWORD *)v50 + 2) = v50 + 16;
            *((_DWORD *)v50 + 3) = v50 + 24;
            *((_DWORD *)v50 + 4) = v50 + 32;
            *((_DWORD *)v50 + 5) = v50 + 40;
            v50[7] = v48;
            qmemcpy(v50 + 40, v39, 32);
            qmemcpy(v50 + 32, v50 + 40, 0x20u);
            qmemcpy(v50 + 24, v50 + 32, 0x20u);
            qmemcpy(v50 + 16, v50 + 24, 0x20u);
            sub_5471C0(v72);
            v70 = v72 * v63;
            sub_5471E0(v72);
            v71 = v72 * v64;
            v50[16] = v50[16] - v70;
            v50[17] = v50[17] + v71;
            v50[24] = v50[24] + v71;
            v50[25] = v50[25] + v70;
            v50[32] = v50[32] + v70;
            v50[33] = v50[33] - v71;
            v50[40] = v50[40] - v71;
            v50[41] = v50[41] - v70;
            v23 = *((_DWORD *)v50 + 19);
            if ( v23 < 0 || v23 >= dword_680F94 )
            {
              v25 = 16;
            }
            else
            {
              v24 = *((_DWORD *)v50 + 17);
              v25 = 0;
              if ( v24 < 0 || v24 < dword_680F80 )
              {
                v25 = 8;
              }
              else if ( v24 > dword_680F84 )
              {
                v25 = 4;
              }
              v26 = *v65;
              if ( *v65 < 0 || v26 < dword_680F78 )
              {
                v25 |= 1u;
              }
              else if ( v26 > dword_680F7C )
              {
                v25 |= 2u;
              }
            }
            *((_BYTE *)v50 + 84) = v25;
            v27 = *((_DWORD *)v50 + 27);
            if ( v27 < 0 || v27 >= dword_680F94 )
            {
              v29 = 16;
            }
            else
            {
              v28 = *((_DWORD *)v50 + 25);
              v29 = 0;
              if ( v28 < 0 || v28 < dword_680F80 )
              {
                v29 = 8;
              }
              else if ( v28 > dword_680F84 )
              {
                v29 = 4;
              }
              v30 = *v66;
              if ( *v66 < 0 || v30 < dword_680F78 )
              {
                v29 |= 1u;
              }
              else if ( v30 > dword_680F7C )
              {
                v29 |= 2u;
              }
            }
            *((_BYTE *)v50 + 116) = v29;
            v31 = *((_DWORD *)v50 + 35);
            if ( v31 < 0 || v31 >= dword_680F94 )
            {
              v33 = 16;
            }
            else
            {
              v32 = *((_DWORD *)v50 + 33);
              v33 = 0;
              if ( v32 < 0 || v32 < dword_680F80 )
              {
                v33 = 8;
              }
              else if ( v32 > dword_680F84 )
              {
                v33 = 4;
              }
              v34 = *v67;
              if ( *v67 < 0 || v34 < dword_680F78 )
              {
                v33 |= 1u;
              }
              else if ( v34 > dword_680F7C )
              {
                v33 |= 2u;
              }
            }
            *((_BYTE *)v50 + 148) = v33;
            v35 = *((_DWORD *)v50 + 43);
            if ( v35 < 0 || v35 >= dword_680F94 )
            {
              v37 = 16;
            }
            else
            {
              v36 = *((_DWORD *)v50 + 41);
              v37 = 0;
              if ( v36 < 0 || v36 < dword_680F80 )
              {
                v37 = 8;
              }
              else if ( v36 > dword_680F84 )
              {
                v37 = 4;
              }
              v38 = *v68;
              if ( *v68 < 0 || v38 < dword_680F78 )
              {
                v37 |= 1u;
              }
              else if ( v38 > dword_680F7C )
              {
                v37 |= 2u;
              }
            }
            *((_BYTE *)v50 + 180) = v37;
            *(float *)&result = COERCE_FLOAT(sub_523340(flt_86FA9C));
          }
        }
      }
    }
  }
  return result;
}
