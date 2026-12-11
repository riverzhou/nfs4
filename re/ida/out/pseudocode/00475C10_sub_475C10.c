int sub_475C10()
{
  int result; // eax
  char *v1; // esi
  char *v2; // edi
  char v3; // al
  char v4; // al
  char *v5; // esi
  char *v6; // edi
  char v7; // al
  char v8; // al
  char *v9; // esi
  char *v10; // edi
  char v11; // al
  char v12; // al
  const char *v13; // [esp-4h] [ebp-138h]
  const char *v14; // [esp-4h] [ebp-138h]
  const char *v15; // [esp-4h] [ebp-138h]
  char v16[300]; // [esp+0h] [ebp-134h] BYREF
  char *v17; // [esp+12Ch] [ebp-8h]
  int v18; // [esp+130h] [ebp-4h]

  v13 = (const char *)sub_4FC9D0();
  sprintf_(v16, "%sCars", v13);
  for ( result = sub_471AB0(); ; result = sub_471BF0() )
  {
    v17 = (char *)result;
    if ( result == 0 )
      break;
    if ( stricmp_() != 0
      && *v17 == 80
      && (IsTable[(unsigned __int8)(v17[1] + 1)] & 0x20) != 0
      && (IsTable[(unsigned __int8)(v17[2] + 1)] & 0x20) != 0
      && (IsTable[(unsigned __int8)(v17[3] + 1)] & 0x20) != 0 )
    {
      v14 = (const char *)sub_4FC9D0();
      sprintf_(v16, "%sCars", v14);
      sub_4A0540();
      v1 = v17;
      v2 = &v16[strlen(v16)];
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
      v5 = aCarViv_0;
      sub_4A0540();
      v6 = &v16[strlen(v16)];
      do
      {
        v7 = *v5;
        *v6 = *v5;
        if ( v7 == 0 )
          break;
        v8 = v5[1];
        v5 += 2;
        v6[1] = v8;
        v6 += 2;
      }
      while ( v8 != 0 );
      v18 = fopen_();
      if ( v18 != 0 )
      {
        fclose_();
        v15 = (const char *)sub_4FC9D0();
        sprintf_(v16, "%sCars", v15);
        sub_4A0540();
        v9 = v17;
        v10 = &v16[strlen(v16)];
        do
        {
          v11 = *v9;
          *v10 = *v9;
          if ( v11 == 0 )
            break;
          v12 = v9[1];
          v9 += 2;
          v10[1] = v12;
          v10 += 2;
        }
        while ( v12 != 0 );
        sub_471E10();
      }
    }
  }
  return result;
}
