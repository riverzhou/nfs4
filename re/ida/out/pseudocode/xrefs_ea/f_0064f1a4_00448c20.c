int __usercall sub_448C20@<eax>(int a1@<eax>, int a2@<edx>)
{
  int v2; // eax
  int v3; // ecx
  int v4; // edx
  int v6; // eax
  float v7; // [esp+0h] [ebp-44h]
  float v8; // [esp+0h] [ebp-44h]
  int v9; // [esp+4h] [ebp-40h]
  float v10; // [esp+8h] [ebp-3Ch]
  int v11; // [esp+18h] [ebp-2Ch]
  int v12; // [esp+1Ch] [ebp-28h]
  float v13; // [esp+20h] [ebp-24h]
  int v14; // [esp+24h] [ebp-20h]
  int v15; // [esp+28h] [ebp-1Ch]
  int v16; // [esp+2Ch] [ebp-18h]
  int v19; // [esp+38h] [ebp-Ch]
  float v20; // [esp+3Ch] [ebp-8h]

  v19 = a2;
  v9 = unk_67614C;
  v10 = unk_676150;
  v14 = 5;
  v15 = dword_7C4CF0;
  if ( dword_7C4BF4 == 2 && dword_689FBC == *(_DWORD *)(*(_DWORD *)(a1 + 536) + 20) )
    v15 = (*(_DWORD *)(a1 + 1364) == 0) ^ dword_7C4CF0;
  while ( --v14 != -1 )
  {
    v11 = *(_DWORD *)(dword_64F1A4 + 84 * v19 + 68);
    v12 = *(_DWORD *)(dword_64F1A4 + 84 * v19 + 72);
    v13 = *(float *)(dword_64F1A4 + 84 * v19 + 56);
    v20 = *(float *)(dword_64F1A4 + 84 * v19 + 60);
    v16 = 0;
    if ( v11 <= v12 )
      v2 = *(_DWORD *)(dword_64F1A4 + 84 * v19 + 72);
    else
      v2 = *(_DWORD *)(dword_64F1A4 + 84 * v19 + 68);
    while ( v2 > v16 )
    {
      if ( v16 <= v12 )
      {
        v7 = (double)v16 * v20 + v20 * dbl_593125;
        if ( sub_448870(a1, v19, v7, v9, v10) != 0 )
        {
          v3 = v15;
          v4 = v19;
          return sub_4F4590(v3, v4);
        }
      }
      if ( v16 <= v11 )
      {
        v8 = -(double)v16 * v13 - v13 * dbl_593125;
        if ( sub_448870(a1, v19, v8, v9, v10) != 0 )
          return sub_4F4590(v15, v19);
      }
      ++v16;
      if ( v11 <= v12 )
        v2 = v12;
      else
        v2 = v11;
    }
    if ( dword_7C4CF0 != 0 )
    {
      v6 = v19 - 1;
      if ( v19 - 1 < 0 )
        v6 += dword_65A9D0;
    }
    else
    {
      v6 = v19 + 1;
      if ( v19 + 1 >= dword_65A9D0 )
        v6 -= dword_65A9D0;
    }
    v19 = v6;
    v9 = 0;
    v10 = 0.0;
  }
  sub_41C590(a2);
  v3 = v15;
  v4 = a2;
  return sub_4F4590(v3, v4);
}
