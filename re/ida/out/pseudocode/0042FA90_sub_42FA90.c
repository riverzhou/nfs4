int __usercall sub_42FA90@<eax>(int a1@<eax>, int a2@<edx>)
{
  int v2; // eax
  char *v4; // esi
  char *v5; // edi
  char v6; // al
  char v7; // al
  char *v8; // esi
  char *v9; // edi
  char v10; // al
  char v11; // al
  const char *v12; // eax
  const char *v13; // eax
  char *v14; // edi
  char *v15; // esi
  char v16; // al
  char v17; // al
  char *v18; // esi
  char *v19; // edi
  char v20; // al
  char v21; // al
  const char *v22; // eax
  const char *v23; // eax
  char *v24; // edi
  char *v25; // esi
  char v26; // al
  char v27; // al
  char *v28; // esi
  char *v29; // edi
  char v30; // al
  char v31; // al
  const char *v32; // eax
  int v33; // eax
  int v34; // [esp-4h] [ebp-348h]
  const char *v35; // [esp-4h] [ebp-348h]
  int v36; // [esp-4h] [ebp-348h]
  int v37; // [esp-4h] [ebp-348h]
  int v38; // [esp-4h] [ebp-348h]
  int v39; // [esp-4h] [ebp-348h]
  char v40[260]; // [esp+0h] [ebp-344h] BYREF
  char v41[260]; // [esp+104h] [ebp-240h] BYREF
  char v42[260]; // [esp+208h] [ebp-13Ch] BYREF
  char *v43; // [esp+30Ch] [ebp-38h]
  int v44; // [esp+310h] [ebp-34h]
  int v45; // [esp+314h] [ebp-30h]
  int i; // [esp+318h] [ebp-2Ch]
  int v47; // [esp+31Ch] [ebp-28h]
  int v48; // [esp+320h] [ebp-24h]
  int v49; // [esp+324h] [ebp-20h]
  int v50; // [esp+328h] [ebp-1Ch]
  int v51; // [esp+32Ch] [ebp-18h]
  int v52; // [esp+330h] [ebp-14h] BYREF
  int j; // [esp+338h] [ebp-Ch]
  int v54; // [esp+33Ch] [ebp-8h]
  int v55; // [esp+340h] [ebp-4h]

  v43 = (char *)a1;
  v47 = a2;
  v45 = 0;
  if ( a2 != 0 )
    v2 = 22;
  else
    v2 = 0;
  v54 = v2;
  if ( dword_5AEBF4 == 0 )
    return 0;
  if ( dword_5CF390[v47] != 0 )
    return 0;
  v4 = v43;
  v5 = v41;
  do
  {
    v6 = *v4;
    *v5 = *v4;
    if ( v6 == 0 )
      break;
    v7 = v4[1];
    v4 += 2;
    v5[1] = v7;
    v5 += 2;
  }
  while ( v7 != 0 );
  v8 = aViv_0;
  v9 = &v41[strlen(v41)];
  do
  {
    v10 = *v8;
    *v9 = *v8;
    if ( v10 == 0 )
      break;
    v11 = v8[1];
    v8 += 2;
    v9[1] = v11;
    v9 += 2;
  }
  while ( v11 != 0 );
  dword_5CF390[v47] = sub_545990();
  if ( dword_5CF390[v47] == 0 )
  {
    if ( strrchr_(496) != 0 )
      v12 = (const char *)(strrchr_(v34) + 1);
    else
      v12 = aNfs4GameAudioe_4;
    sub_4010E0("AMF=%d %s(%d) ", 11, v12, v34);
  }
  memset_();
  v44 = 0;
  v48 = 0;
  v49 = 0;
  v35 = (const char *)sub_4FC9D0(*(_DWORD *)v40);
  sprintf_(v42, "%sengine", v35);
  if ( v44 == 0 )
  {
    sub_42AA20((int)v43, v54);
    v45 = 1;
    *(_BYTE *)dword_5CF390[v47] = dword_5CF098[3 * v54];
    v44 = 1;
  }
  v50 = sub_510620();
  if ( v49 == 0 )
  {
    sub_510890(&v52, aCarengLtb);
    if ( v52 != 0 )
    {
      v49 = sub_545990();
      if ( v49 == 0 )
      {
        if ( strrchr_(534) != 0 )
          v13 = (const char *)(strrchr_(v36) + 1);
        else
          v13 = aNfs4GameAudioe_7;
        sub_4010E0("AMF=%d %s(%d) ", 12, v13, v36);
      }
      fseek_();
      fread_(v51, v52);
    }
    else
    {
      v14 = v40;
      v15 = (char *)sub_4FC9D0(*(_DWORD *)v40);
      do
      {
        v16 = *v15;
        *v14 = *v15;
        if ( v16 == 0 )
          break;
        v17 = v15[1];
        v15 += 2;
        v14[1] = v17;
        v14 += 2;
      }
      while ( v17 != 0 );
      v18 = aEngineLtb;
      v19 = &v40[strlen(v40)];
      do
      {
        v20 = *v18;
        *v19 = *v18;
        if ( v20 == 0 )
          break;
        v21 = v18[1];
        v18 += 2;
        v19[1] = v21;
        v19 += 2;
      }
      while ( v21 != 0 );
      v49 = sub_548540(*(_DWORD *)v40);
      if ( v49 == 0 )
      {
        if ( strrchr_(544) != 0 )
          v22 = (const char *)(strrchr_(v37) + 1);
        else
          v22 = aNfs4GameAudioe_10;
        sub_4010E0("AMF=%d %s(%d) ", 15, v22, v37);
      }
    }
  }
  if ( v48 == 0 )
  {
    sub_510890(&v52, aCarengCtb);
    if ( v52 != 0 )
    {
      v48 = sub_545990();
      if ( v48 == 0 )
      {
        if ( strrchr_(564) != 0 )
          v23 = (const char *)(strrchr_(v38) + 1);
        else
          v23 = aNfs4GameAudioe_13;
        sub_4010E0("AMF=%d %s(%d) ", 13, v23, v38);
      }
      fseek_();
      fread_(v51, v52);
    }
    else
    {
      v24 = v40;
      v25 = (char *)sub_4FC9D0(*(_DWORD *)v40);
      do
      {
        v26 = *v25;
        *v24 = *v25;
        if ( v26 == 0 )
          break;
        v27 = v25[1];
        v25 += 2;
        v24[1] = v27;
        v24 += 2;
      }
      while ( v27 != 0 );
      v28 = aEngineCtb;
      v29 = &v40[strlen(v40)];
      do
      {
        v30 = *v28;
        *v29 = *v28;
        if ( v30 == 0 )
          break;
        v31 = v28[1];
        v28 += 2;
        v29[1] = v31;
        v29 += 2;
      }
      while ( v31 != 0 );
      v48 = sub_548540(*(_DWORD *)v40);
      if ( v48 == 0 )
      {
        if ( strrchr_(574) != 0 )
          v32 = (const char *)(strrchr_(v39) + 1);
        else
          v32 = aNfs4GameAudioe_16;
        sub_4010E0("AMF=%d %s(%d) ", 14, v32, v39);
      }
    }
  }
  sub_510850();
  if ( v44 != 0 && v48 != 0 && v49 != 0 )
  {
    for ( i = 0; i < 2; ++i )
    {
      if ( i != 0 )
        v33 = v49;
      else
        v33 = v48;
      v55 = v33;
      dword_5CF398[2 * v47 + i] = v33;
      if ( *(_BYTE *)(v55 + 5) == 0 )
      {
        for ( j = 0; j < 8; ++j )
        {
          *(_DWORD *)(v55 + 4 * j + 296) += v55 + 296 + 4 * j;
          *(_DWORD *)(v55 + 4 * j + 328) = v55 + 328 + 4 * j + *(_DWORD *)(4 * j + v55 + 328);
        }
        *(_BYTE *)(v55 + 5) = 1;
      }
    }
    *(_DWORD *)(dword_5CF390[v47] + 4) = 0;
    *(_WORD *)(dword_5CF390[v47] + 20) = 0;
    *(_BYTE *)(dword_5CF390[v47] + 19) = 0;
    for ( j = 0; j < 16; ++j )
    {
      if ( *(int *)(dword_5CF398[2 * v47 + (j >= 8)] + ((j - (__CFSHL__(j >> 31, 3) + 8 * (j >> 31))) >> 3) + 29) >> 24 >= 0 )
        *(_BYTE *)(dword_5CF390[v47] + 19) = j + 1;
      *(_DWORD *)(dword_5CF390[v47] + 12 * j + 36) = -1;
      *(_DWORD *)(dword_5CF390[v47] + 12 * j + 228) = -1;
    }
    if ( dword_7C4BEC != 1 && v47 == 0 || v47 == 1 )
      sub_54B934();
  }
  return v45;
}
