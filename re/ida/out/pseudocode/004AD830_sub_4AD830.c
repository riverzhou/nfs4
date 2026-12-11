int __usercall sub_4AD830@<eax>(const char *a1@<edx>, int *a2@<ecx>, int a3@<ebx>)
{
  const char *v3; // eax
  int v4; // ecx
  char *v5; // edi
  char *v6; // esi
  char v7; // al
  char v8; // al
  char *v9; // edi
  char *v10; // esi
  char v11; // al
  char v12; // al
  char *v13; // esi
  char *v14; // edi
  char v15; // al
  char v16; // al
  char *v17; // esi
  char *v18; // edi
  char v19; // al
  char v20; // al
  char *v21; // esi
  char *v22; // edi
  char v23; // al
  char v24; // al
  char *v25; // esi
  char *v26; // edi
  char v27; // al
  char v28; // al
  int result; // eax
  int v30; // ecx
  int v31; // ecx
  const char *v32; // eax
  int v33; // [esp-8h] [ebp-1Ch]
  const char *v34; // [esp-4h] [ebp-18h]
  int v37; // [esp+10h] [ebp-4h]

  v37 = -1;
  v3 = (const char *)sub_530080(a2);
  sprintf_(a1, "%s", v3);
  if ( dword_7C3C10 == 5 || dword_7C3C10 == 4 )
  {
    if ( *(_WORD *)(a3 + 2 * *a2) == 625 )
    {
      v5 = (char *)a1;
      v6 = (char *)sub_530080(v4);
      do
      {
        v7 = *v6;
        *v5 = *v6;
        if ( v7 == 0 )
          break;
        v8 = v6[1];
        v6 += 2;
        v5[1] = v8;
        v5 += 2;
      }
      while ( v8 != 0 );
    }
    if ( *(_WORD *)(a3 + 2 * *a2) == 810 )
    {
      v9 = (char *)a1;
      v10 = (char *)sub_530080(v4);
      do
      {
        v11 = *v10;
        *v9 = *v10;
        if ( v11 == 0 )
          break;
        v12 = v10[1];
        v10 += 2;
        v9[1] = v12;
        v9 += 2;
      }
      while ( v12 != 0 );
    }
  }
  if ( dword_7C4BEC <= 1 )
  {
    if ( stricmp_() == 0 && *a2 >= 5 )
      v37 = *a2 - 5;
    if ( stricmp_() == 0 )
      v37 = *a2;
    if ( stricmp_() == 0 )
      v37 = *a2;
    if ( stricmp_() == 0 )
      v37 = *a2;
    if ( stricmp_() == 0 )
      v37 = dword_7C4B40;
    if ( v37 != -1 && sub_472EA0() == 0 )
    {
      switch ( sub_473030() )
      {
        case 0:
          v13 = aAaa_0;
          v14 = (char *)&a1[strlen(a1)];
          do
          {
            v15 = *v13;
            *v14 = *v13;
            if ( v15 == 0 )
              break;
            v16 = v13[1];
            v13 += 2;
            v14[1] = v16;
            v14 += 2;
          }
          while ( v16 != 0 );
          break;
        case 1:
          v17 = aAa_0;
          v18 = (char *)&a1[strlen(a1)];
          do
          {
            v19 = *v17;
            *v18 = *v17;
            if ( v19 == 0 )
              break;
            v20 = v17[1];
            v17 += 2;
            v18[1] = v20;
            v18 += 2;
          }
          while ( v20 != 0 );
          break;
        case 2:
          v21 = aA_0;
          v22 = (char *)&a1[strlen(a1)];
          do
          {
            v23 = *v21;
            *v22 = *v21;
            if ( v23 == 0 )
              break;
            v24 = v21[1];
            v21 += 2;
            v22[1] = v24;
            v22 += 2;
          }
          while ( v24 != 0 );
          break;
        case 3:
          v25 = aB_2;
          v26 = (char *)&a1[strlen(a1)];
          do
          {
            v27 = *v25;
            *v26 = *v25;
            if ( v27 == 0 )
              break;
            v28 = v25[1];
            v25 += 2;
            v26[1] = v28;
            v26 += 2;
          }
          while ( v28 != 0 );
          break;
        default:
          break;
      }
    }
  }
  result = stricmp_();
  if ( result == 0 )
  {
    v34 = (const char *)sub_530080(v30);
    v33 = dword_7C4CEC;
    v32 = (const char *)sub_530080(v31);
    return sprintf_(a1, "%s (%d %s)", v32, v33, v34);
  }
  return result;
}
