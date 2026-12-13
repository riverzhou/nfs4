int sub_4327B0()
{
  int v0; // ecx
  int v1; // eax
  int v2; // ebx
  int v3; // eax
  int v4; // ecx
  int v5; // ecx
  int v6; // ecx
  int v7; // ecx
  int v8; // ecx
  int v9; // ecx
  int v10; // ecx
  int v11; // edx
  int v12; // ecx
  _DWORD v14[7]; // [esp+0h] [ebp-34h] BYREF
  int v15; // [esp+1Ch] [ebp-18h]
  int v16; // [esp+20h] [ebp-14h]
  int v17; // [esp+24h] [ebp-10h]
  int v18; // [esp+28h] [ebp-Ch]
  int j; // [esp+2Ch] [ebp-8h]
  int i; // [esp+30h] [ebp-4h]

  v17 = 0;
  v18 = 0;
  sub_432F80(dword_64F1AC);
  dword_64F1B0 = sub_548540(v14[0]);
  dword_64F1AC = dword_64F1B0;
  sub_432780((int)v14, 36, dword_64F1B0);
  dword_655B9C = v15;
  dword_65A9D0 = v16;
  dword_64F1A4 = dword_64F1AC;
  dword_64F1AC += 84 * v16;
  sub_432780((int)dword_5E05B4, 1512 * (v15 + 1), dword_64F1AC);
  v0 = dword_64F1AC;
  for ( i = 0; ; ++i )
  {
    dword_64F1AC = v0;
    if ( i > dword_655B9C )
      break;
    dword_5E0624[378 * i] = v0;
    v5 = 12 * dword_5E060C[378 * i] + v0;
    dword_5E0628[378 * i] = v5;
    v6 = 4 * dword_5E060C[378 * i] + v5;
    dword_5E0B54[378 * i] = v6;
    v7 = 24 * dword_5E0B38[378 * i] + v6;
    dword_5E0B60[378 * i] = v7;
    v8 = 20 * dword_5E0B5C[378 * i] + v7;
    dword_5E0B68[378 * i] = v8;
    v9 = 20 * dword_5E0B64[378 * i] + v8;
    dword_5E0B70[378 * i] = v9;
    v10 = 16 * dword_5E0B6C[378 * i] + v9;
    dword_5E0B78[378 * i] = v10;
    v4 = 16 * dword_5E0B74[378 * i] + v10;
    for ( j = 0; ; ++j )
    {
      dword_64F1AC = v4;
      v1 = 378 * i;
      if ( j >= 11 )
        break;
      v2 = v1 * 4 + 4 * j;
      v3 = 4 * j + 1512 * i;
      if ( *(int *)((char *)dword_5E05B4 + v2) != 0 )
      {
        *(int *)((char *)&dword_5E05E0 + v3) = v4;
        v4 += 13 * dword_5E05B4[378 * i + j];
      }
      else
      {
        *(int *)((char *)&dword_5E05E0 + v3) = 0;
      }
    }
    sub_4325F0(&dword_5E05B4[v1 + 345]);
    sub_4325F0(&dword_5E05B4[378 * i + 347]);
    sub_4325F0(&dword_5E05B4[378 * i + 349]);
    sub_4325F0(&dword_5E05B4[378 * i + 351]);
    v0 = dword_64F1AC;
  }
  sub_432780((int)&dword_64F194, 4, v0);
  sub_4325F0(&dword_64F194);
  sub_432780((int)&dword_64F19C, v11, v12);
  sub_4325F0(&dword_64F19C);
  dword_5E05B0 = dword_64F19C;
  return dword_64F19C;
}
