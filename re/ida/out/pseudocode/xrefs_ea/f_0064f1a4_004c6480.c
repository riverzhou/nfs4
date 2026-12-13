_WORD *__userpurge sub_4C6480@<eax>(_WORD *result@<eax>, float a2, float a3, float a4, int a5, __int16 a6)
{
  float *v6; // esi
  float v7; // [esp+4h] [ebp-10h]
  float v8; // [esp+28h] [ebp+14h]
  float v9; // [esp+2Ch] [ebp+18h]
  float v10; // [esp+30h] [ebp+1Ch]

  v6 = (float *)(dword_64F1A4 + 84 * a5);
  v7 = *v6++;
  v8 = a2 - v7;
  v9 = a3 - *v6;
  v10 = a4 - v6[1];
  result[1] = a5;
  *result = a6;
  result[2] = (int)(v8 * flt_598DF9) >> 8;
  result[3] = (int)(v9 * flt_598DF9) >> 8;
  result[4] = (int)(v10 * flt_598DF9) >> 8;
  return result;
}
