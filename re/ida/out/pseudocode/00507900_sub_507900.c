_DWORD *__userpurge sub_507900@<eax>(int a1@<eax>, int a2@<edx>, int a3@<ecx>, int a4@<ebx>, _DWORD *a5@<esi>, int a6)
{
  int v6; // ecx
  unsigned int v7; // eax
  double v8; // st7
  double v9; // st6
  double v10; // st7
  double v11; // st6
  double v12; // st7
  double v13; // st6
  double v14; // st7
  double v15; // st6
  double v16; // st7
  _DWORD *v17; // edi
  float v19[32]; // [esp+0h] [ebp-D2h] BYREF
  _BYTE v20[48]; // [esp+80h] [ebp-52h] BYREF
  float v21; // [esp+B0h] [ebp-22h]
  float v22; // [esp+B4h] [ebp-1Eh]
  float v23; // [esp+B8h] [ebp-1Ah]
  float v24; // [esp+BCh] [ebp-16h]
  float v25; // [esp+C0h] [ebp-12h]
  float v26; // [esp+C4h] [ebp-Eh]
  float v27; // [esp+C8h] [ebp-Ah]
  float v28; // [esp+CCh] [ebp-6h]
  float v29; // [esp+D0h] [ebp-2h]
  float v30; // [esp+D4h] [ebp+2h]
  float v31; // [esp+D8h] [ebp+6h]
  float v32; // [esp+DCh] [ebp+Ah]
  float v33; // [esp+E0h] [ebp+Eh]
  float v34; // [esp+E4h] [ebp+12h]
  float v35; // [esp+E8h] [ebp+16h]
  float v36; // [esp+ECh] [ebp+1Ah]
  float v37; // [esp+F0h] [ebp+1Eh]
  float v38; // [esp+F4h] [ebp+22h]
  int v39; // [esp+FCh] [ebp+2Ah]
  __int64 v40; // [esp+100h] [ebp+2Eh]
  int v41; // [esp+108h] [ebp+36h]
  int v42; // [esp+10Ch] [ebp+3Ah]
  int v43; // [esp+110h] [ebp+3Eh]
  int v44; // [esp+114h] [ebp+42h]
  float *v45; // [esp+118h] [ebp+46h]
  int v46; // [esp+11Ch] [ebp+4Ah]
  int v47; // [esp+120h] [ebp+4Eh]
  int v48; // [esp+124h] [ebp+52h]
  int v49; // [esp+128h] [ebp+56h]
  int v50; // [esp+12Ch] [ebp+5Ah]
  int v51; // [esp+130h] [ebp+5Eh]
  int v52; // [esp+134h] [ebp+62h]
  _DWORD *v53; // [esp+138h] [ebp+66h]
  int v54; // [esp+13Ch] [ebp+6Ah]
  int v55; // [esp+140h] [ebp+6Eh]
  int v56; // [esp+144h] [ebp+72h]
  int v57; // [esp+148h] [ebp+76h]
  int v58; // [esp+14Ch] [ebp+7Ah]

  v53 = a5;
  v43 = a1;
  v44 = a2;
  v48 = a4;
  v41 = a3;
  v57 = *(_DWORD *)(a2 + 2444);
  v58 = *(_DWORD *)(a2 + 2444);
  v40 = qword_829058;
  v45 = nullptr;
  v46 = 0;
  v47 = 0;
  if ( *(_DWORD *)(a2 + 1524) != 0 )
    v57 = -1;
  v47 = sub_4EDB40(a3, aLicense_0);
  if ( v47 >= 0 )
  {
    v45 = (float *)(12 * v47 + *(_DWORD *)(v44 + 2584) + 92);
    if ( ((int (*)(void))strstr_)() != 0 )
      v46 = 1;
    v7 = *(_DWORD *)(v44 + 2308);
    if ( v7 < 2 )
    {
      if ( v7 == 1 )
      {
        v42 = sub_4EDB40(v6, aLicmed);
        if ( v42 >= 0 )
          v45 = (float *)(12 * v42 + *(_DWORD *)(v44 + 2584) + 92);
      }
    }
    else if ( v7 <= 2 )
    {
      v42 = sub_4EDB40(v6, aLiclow);
      if ( v42 >= 0 )
        v45 = (float *)(12 * v42 + *(_DWORD *)(v44 + 2584) + 92);
    }
    else if ( v7 == 3 )
    {
      goto LABEL_37;
    }
  }
  if ( v45 != nullptr && *(_BYTE *)(v47 + v44 + 2676) == 0 )
  {
    if ( v46 != 0 )
    {
      v54 = v45[2] >= 0.0 ? -1097229926 : 1050253722;
      v36 = *(float *)&v54;
      v37 = 0.0;
      v38 = 0.0;
      v33 = 0.0;
      v34 = 0.050000001;
      v35 = 0.0;
    }
    else
    {
      v55 = v45[2] >= 0.0 ? -1102263091 : 1045220557;
      v36 = *(float *)&v55;
      v37 = 0.0;
      v38 = 0.0;
      v33 = 0.0;
      v34 = 0.079999998;
      v35 = 0.0;
    }
    v8 = *v45 - v36;
    v9 = v45[1] - v37;
    v23 = v45[2] - v38;
    v22 = v9;
    v21 = v8;
    v23 = v23 + v35;
    v22 = v22 + v34;
    v21 = v21 + v33;
    v10 = *v45 + v36;
    v11 = v45[1] + v37;
    v26 = v45[2] + v38;
    v25 = v11;
    v24 = v10;
    v26 = v26 + v35;
    v25 = v25 + v34;
    v24 = v24 + v33;
    v12 = *v45 + v36;
    v13 = v45[1] + v37;
    v29 = v45[2] + v38;
    v28 = v13;
    v27 = v12;
    v29 = v29 - v35;
    v28 = v28 - v34;
    v27 = v27 - v33;
    v14 = *v45 - v36;
    v15 = v45[1] - v37;
    v32 = v45[2] - v38;
    v31 = v15;
    v30 = v14;
    v32 = v32 - v35;
    v31 = v31 - v34;
    v30 = v30 - v33;
    sub_54BB90(v20);
    sub_454100(v19);
    if ( (((unsigned __int8)(LOBYTE(v19[21]) | LOBYTE(v19[13]) | LOBYTE(v19[5])) | LOBYTE(v19[29])) & 0x10) != 0
      || dword_686370 == (v19[17] - v19[9]) * (v19[0] - v19[8]) > (v19[16] - v19[8]) * (v19[1] - v19[9])
      || dword_686370 == (v19[25] - v19[17]) * (v19[0] - v19[16]) > (v19[24] - v19[16]) * (v19[1] - v19[17]) )
    {
      v56 = dword_828FD8;
      dword_828FD8 += 223;
      LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
      if ( dword_828FD8 - dword_828FD0 <= dword_828FD4 )
      {
        v49 = v56 + 64;
        v50 = v56 + 96;
        v51 = v56 + 128;
        v52 = v56 + 160;
        *(_WORD *)(v56 + 4) = 0;
        *(_DWORD *)v56 = 0;
        *(_WORD *)(v56 + 6) = 2;
        *(_DWORD *)(v56 + 24) = &word_828F5C;
        *(_DWORD *)(v56 + 8) = v49;
        *(_DWORD *)(v56 + 12) = v50;
        *(_DWORD *)(v56 + 16) = v51;
        *(_DWORD *)(v56 + 20) = v52;
        *(float *)(v56 + 28) = v19[2];
        qmemcpy((void *)v49, v19, 32);
        qmemcpy((void *)v50, &v19[8], 32);
        qmemcpy((void *)v51, &v19[16], 32);
        qmemcpy((void *)v52, &v19[24], 32);
        if ( dword_8287C8 == 0 )
        {
          *(_DWORD *)(v52 + 8) = a6;
          *(float *)(v51 + 8) = *(float *)(v52 + 8);
          *(float *)(v50 + 8) = *(float *)(v51 + 8);
          *(float *)(v49 + 8) = *(float *)(v50 + 8);
        }
        if ( dword_7C4CF4 != 0 )
        {
          *(float *)(v49 + 24) = *(float *)(v44 + 2660);
          *(float *)(v49 + 28) = *(float *)(v44 + 2656);
          *(float *)(v50 + 24) = *(float *)(v44 + 2652);
          *(float *)(v50 + 28) = *(float *)(v44 + 2656);
          *(float *)(v51 + 24) = *(float *)(v44 + 2652);
          *(float *)(v51 + 28) = *(float *)(v44 + 2664);
          v16 = *(float *)(v44 + 2660);
        }
        else
        {
          *(float *)(v49 + 24) = *(float *)(v44 + 2652);
          *(float *)(v49 + 28) = *(float *)(v44 + 2656);
          *(float *)(v50 + 24) = *(float *)(v44 + 2660);
          *(float *)(v50 + 28) = *(float *)(v44 + 2656);
          *(float *)(v51 + 24) = *(float *)(v44 + 2660);
          *(float *)(v51 + 28) = *(float *)(v44 + 2664);
          v16 = *(float *)(v44 + 2652);
        }
        *(float *)(v52 + 24) = v16;
        *(float *)(v52 + 28) = *(float *)(v44 + 2664);
        *(_DWORD *)(v49 + 16) = v57;
        *(_DWORD *)(v50 + 16) = v57;
        *(_DWORD *)(v51 + 16) = v58;
        *(_DWORD *)(v52 + 16) = v58;
        sub_510A70();
      }
      else
      {
        sub_4010E0(aRenderGettmRam_4);
      }
    }
  }
LABEL_37:
  v39 = HIDWORD(v40);
  v17 = v53;
  *v53 = v40;
  v17[1] = v39;
  return v53;
}
