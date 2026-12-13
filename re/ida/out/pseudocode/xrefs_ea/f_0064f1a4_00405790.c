int __usercall sub_405790@<eax>(int result@<eax>)
{
  int *v1; // ecx
  int v2; // eax
  int v3; // eax
  int *v4; // edx
  int v5; // eax
  int v6; // eax
  float v7; // [esp+4h] [ebp-34h]
  float v8; // [esp+8h] [ebp-30h]
  float v9; // [esp+Ch] [ebp-2Ch]
  float v10; // [esp+10h] [ebp-28h]
  float v11; // [esp+14h] [ebp-24h]
  float v12; // [esp+18h] [ebp-20h]
  float v13; // [esp+1Ch] [ebp-1Ch]
  float v14; // [esp+20h] [ebp-18h]
  int v15; // [esp+24h] [ebp-14h]
  int v16; // [esp+28h] [ebp-10h]
  float v17; // [esp+2Ch] [ebp-Ch]
  int v18; // [esp+30h] [ebp-8h]
  int v19; // [esp+34h] [ebp-4h]

  v16 = result;
  if ( *(_DWORD *)(result + 664) != 0 )
  {
    v9 = *(float *)(dword_64F1A4 + 84 * (**(int **)(v16 + 664) >> 16)) - *(float *)(v16 + 8);
    v12 = *(float *)(dword_64F1A4 + 84 * (**(int **)(v16 + 664) >> 16) + 8) - *(float *)(v16 + 16);
    v1 = *(int **)(v16 + 664);
    v2 = (*(int *)((char *)v1 + 2) >> 16) / 2;
    if ( v2 < 0 )
    {
      v3 = (*v1 >> 16) + v2;
      if ( v3 < 0 )
        v3 += dword_65A9D0;
    }
    else
    {
      v3 = (*v1 >> 16) + v2;
      if ( v3 >= dword_65A9D0 )
        v3 -= dword_65A9D0;
    }
    v18 = v3;
    v10 = *(float *)(dword_64F1A4 + 84 * v3) - *(float *)(v16 + 8);
    v13 = *(float *)(dword_64F1A4 + 84 * v3 + 8) - *(float *)(v16 + 16);
    v4 = *(int **)(v16 + 664);
    v5 = *(int *)((char *)v4 + 2) >> 16;
    if ( v5 < 0 )
    {
      v6 = (*v4 >> 16) + v5;
      if ( v6 < 0 )
        v6 += dword_65A9D0;
    }
    else
    {
      v6 = (*v4 >> 16) + v5;
      if ( v6 >= dword_65A9D0 )
        v6 -= dword_65A9D0;
    }
    v15 = v6;
    v11 = *(float *)(dword_64F1A4 + 84 * v6) - *(float *)(v16 + 8);
    v14 = *(float *)(dword_64F1A4 + 84 * v6 + 8) - *(float *)(v16 + 16);
    v8 = v11 * v11 + v14 * v14;
    v19 = 0;
    v17 = v9 * v9 + v12 * v12;
    v7 = v10 * v10 + v13 * v13;
    if ( v7 < (double)v17 )
    {
      v17 = v10 * v10 + v13 * v13;
      v19 = 1;
    }
    if ( v8 < (double)v17 )
    {
      v17 = v11 * v11 + v14 * v14;
      v19 = 2;
    }
    sub_547250(*(&v9 + v19), *(&v12 + v19));
    result = v16;
    *(float *)(v16 + 676) = v8;
  }
  return result;
}
