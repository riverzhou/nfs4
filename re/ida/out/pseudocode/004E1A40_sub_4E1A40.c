int sub_4E1A40()
{
  int result; // eax
  CHAR *v1; // esi
  CHAR *v2; // edi
  CHAR v3; // al
  CHAR v4; // al
  _BYTE v5[256]; // [esp+0h] [ebp-330h] BYREF
  CHAR KeyName[256]; // [esp+100h] [ebp-230h] BYREF
  CHAR ReturnedString[256]; // [esp+200h] [ebp-130h] BYREF
  int i; // [esp+300h] [ebp-30h]
  unsigned int v9; // [esp+304h] [ebp-2Ch] BYREF
  int v10; // [esp+308h] [ebp-28h] BYREF
  int v11; // [esp+30Ch] [ebp-24h] BYREF
  int v12; // [esp+310h] [ebp-20h] BYREF
  int v13; // [esp+314h] [ebp-1Ch] BYREF
  int v14; // [esp+318h] [ebp-18h] BYREF
  int v15; // [esp+31Ch] [ebp-14h] BYREF
  int v16; // [esp+320h] [ebp-10h] BYREF
  int v17; // [esp+324h] [ebp-Ch] BYREF
  int v18; // [esp+328h] [ebp-8h] BYREF
  float v19; // [esp+32Ch] [ebp-4h] BYREF

  result = 768;
  qmemcpy(dword_81ACF4, unk_5BCAF8, 768);
  for ( i = 0; i < 32; ++i )
  {
    v5[0] = 0;
    sprintf_(KeyName, "glow%d", i);
    if ( GetPrivateProfileStringA(aTrackGlows_0, KeyName, &byte_599F59, ReturnedString, 0x100u, FileName) != 0 )
    {
      v1 = ReturnedString;
      v2 = v5;
      do
      {
        v3 = *v1;
        *v2 = *v1;
        if ( v3 == 0 )
          break;
        v4 = v1[1];
        v1 += 2;
        v2[1] = v4;
        v2 += 2;
      }
      while ( v4 != 0 );
    }
    if ( v5[0] != 0 )
    {
      v9 = HIBYTE(dword_81ACF4[6 * i]);
      v10 = (unsigned __int8)BYTE2(dword_81ACF4[6 * i]);
      v11 = (unsigned __int8)BYTE1(dword_81ACF4[6 * i]);
      v12 = (unsigned __int8)dword_81ACF4[6 * i];
      v13 = *(int *)((char *)&dword_81ACF4[6 * i] + 2) >> 16;
      v14 = (unsigned __int8)byte_81ACFA[24 * i];
      v15 = (unsigned __int8)byte_81ACFB[24 * i];
      v19 = flt_81ACFC[6 * i];
      v16 = (dword_81AD00[6 * i] - (__CFSHL__(dword_81AD00[6 * i] >> 31, 6) + (dword_81AD00[6 * i] >> 31 << 6))) >> 6;
      v17 = (dword_81AD04[6 * i] - (__CFSHL__(dword_81AD04[6 * i] >> 31, 6) + (dword_81AD04[6 * i] >> 31 << 6))) >> 6;
      v18 = dword_81AD08[6 * i];
      sscanf_(
        v5,
        "[%d,%d,%d,%d], %d, %d, %d, %f, (%d, %d), T%d",
        &v9,
        &v10,
        &v11,
        &v12,
        &v13,
        &v14,
        &v15,
        &v19,
        &v16,
        &v17,
        &v18);
      dword_81ACF4[6 * i] = (unsigned __int8)v12
                          | ((unsigned __int8)v11 << 8)
                          | ((unsigned __int8)v9 << 24)
                          | ((unsigned __int8)v10 << 16);
      word_81ACF8[12 * i] = v13;
      byte_81ACFA[24 * i] = v14;
      byte_81ACFB[24 * i] = v15;
      flt_81ACFC[6 * i] = v19;
      dword_81AD00[6 * i] = v16 << 6;
      dword_81AD04[6 * i] = v17 << 6;
      dword_81AD08[6 * i] = v18;
    }
    result = i;
  }
  return result;
}
