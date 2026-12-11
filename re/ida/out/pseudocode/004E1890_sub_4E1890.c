int sub_4E1890()
{
  int result; // eax
  CHAR String[256]; // [esp+14h] [ebp-204h] BYREF
  CHAR KeyName[256]; // [esp+114h] [ebp-104h] BYREF
  int i; // [esp+214h] [ebp-4h]

  for ( i = 0; i < 32; ++i )
  {
    sprintf_(KeyName, "glow%d", i);
    sprintf_(
      String,
      "[%d,%d,%d,%d], %d, %d, %d, %0.2f, (%d, %d), T%d",
      HIBYTE(dword_81ACF4[6 * i]),
      (unsigned __int8)BYTE2(dword_81ACF4[6 * i]),
      BYTE1(dword_81ACF4[6 * i]),
      (unsigned __int8)dword_81ACF4[6 * i],
      *(int *)((char *)&dword_81ACF4[6 * i] + 2) >> 16,
      (unsigned __int8)byte_81ACFA[24 * i],
      (unsigned __int8)byte_81ACFB[24 * i],
      flt_81ACFC[6 * i],
      (dword_81AD00[6 * i] - (__CFSHL__(dword_81AD00[6 * i] >> 31, 6) + (dword_81AD00[6 * i] >> 31 << 6))) >> 6,
      (dword_81AD04[6 * i] - (__CFSHL__(dword_81AD04[6 * i] >> 31, 6) + (dword_81AD04[6 * i] >> 31 << 6))) >> 6,
      dword_81AD08[6 * i]);
    WritePrivateProfileStringA(aTrackGlows, KeyName, String, FileName);
    result = i;
  }
  return result;
}
